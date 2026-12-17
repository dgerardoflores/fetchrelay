use base64::{Engine as _, engine::general_purpose};
use reqwest::header::{ACCEPT_ENCODING, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue};
use reqwest::multipart::{Form, Part};
use reqwest::{Client, Method, RequestBuilder};
use fetchrelay_core::domain::headers::Headers;
use fetchrelay_core::domain::model::Auth;
use fetchrelay_core::domain::request::{HttpMethod, graphql_body};
use fetchrelay_core::domain::resolved::{
    FieldValue, ResolvedBody, ResolvedField, ResolvedRequest, is_multipart_form,
};

use crate::auth::auth_header;
use crate::error::SendError;
use crate::response::ACCEPTED_ENCODINGS;

/// A request ready to send.
pub(crate) struct Built {
    pub(crate) request: reqwest::Request,
    /// Whether it carries anything beyond its URL (headers, auth or a body)
    /// that a redirect to plain HTTP would expose.
    pub(crate) has_payload: bool,
}

pub(crate) fn build(client: &Client, request: ResolvedRequest<'_>) -> Result<Built, SendError> {
    let url = request.full_url();
    let ResolvedRequest {
        method,
        mut headers,
        auth,
        body,
        ..
    } = request;
    let has_payload =
        !headers.is_empty() || !matches!(auth, Auth::None) || !matches!(body, ResolvedBody::None);
    let multipart = matches!(&body, ResolvedBody::Multipart(_)) || matches!(&body, ResolvedBody::Form(fields)
        if is_multipart_form(fields) || headers.iter().any(|(name, value)| is_multipart_type(name, value)));
    if multipart {
        headers.retain(|name, value| !is_multipart_type(name, value));
    }
    let builder = client.request(reqwest_method(&method), url);
    let request = with_body(
        builder.headers(header_map(headers, &auth)?),
        body,
        multipart,
    )?
    .build()
    .map_err(SendError::Transport)?;
    Ok(Built {
        request,
        has_payload,
    })
}

/// A `Content-Type: multipart/…` row, which can't carry the boundary the
/// form is sent with.
fn is_multipart_type(name: &str, value: &str) -> bool {
    name.eq_ignore_ascii_case(CONTENT_TYPE.as_str())
        && value
            .trim_start()
            .get(..10)
            .is_some_and(|kind| kind.eq_ignore_ascii_case("multipart/"))
}

fn reqwest_method(method: &HttpMethod) -> Method {
    match method {
        HttpMethod::Get => Method::GET,
        HttpMethod::Post => Method::POST,
        HttpMethod::Put => Method::PUT,
        HttpMethod::Patch => Method::PATCH,
        HttpMethod::Delete => Method::DELETE,
        HttpMethod::Head => Method::HEAD,
        HttpMethod::Options => Method::OPTIONS,
    }
}

/// The header rows, then the auth header, which replaces any row with its
/// name, then the encodings FetchRelay decodes unless the rows name their own.
fn header_map(headers: Headers, auth: &Auth<String>) -> Result<HeaderMap, SendError> {
    let mut map = HeaderMap::with_capacity(headers.len() + 2);
    for (name, value) in headers {
        let name =
            HeaderName::from_bytes(name.as_bytes()).map_err(|_| SendError::HeaderName(name))?;
        let value = HeaderValue::try_from(value)
            .map_err(|_| SendError::HeaderValue(name.as_str().to_owned()))?;
        // Two rows with one name are two headers on the wire, as in curl.
        map.append(name, value);
    }
    if let Some((name, value)) = auth_header(auth)? {
        map.insert(name, value);
    }
    if !map.contains_key(ACCEPT_ENCODING) {
        map.insert(
            ACCEPT_ENCODING,
            HeaderValue::from_static(ACCEPTED_ENCODINGS),
        );
    }
    Ok(map)
}

fn with_body(
    builder: RequestBuilder,
    body: ResolvedBody<'_>,
    multipart: bool,
) -> Result<RequestBuilder, SendError> {
    Ok(match body {
        ResolvedBody::None => builder,
        ResolvedBody::Json(text) | ResolvedBody::Text(text) if text.is_empty() => builder,
        ResolvedBody::Json(text) | ResolvedBody::Text(text) => builder.body(text),
        ResolvedBody::GraphQl { query, variables }
            if query.trim().is_empty() && variables.trim().is_empty() =>
        {
            builder
        }
        ResolvedBody::GraphQl { query, variables } => {
            builder.body(graphql_body(&query, &variables).map_err(SendError::GraphQl)?)
        }
        ResolvedBody::Form(fields) => with_form(builder, fields, multipart)?,
        ResolvedBody::Multipart(fields) => with_form(builder, fields, true)?,
        ResolvedBody::UrlEncoded(fields) => {
            if fields.iter().any(|f| matches!(f.value, FieldValue::File { .. })) {
                return Err(SendError::InvalidFormFile);
            }
            with_form(builder, fields, false)?
        }
        ResolvedBody::Binary(data) => builder.body(general_purpose::STANDARD.decode(data)?),
    })
}

/// Urlencoded unless [`is_multipart_form`].
fn with_form(
    builder: RequestBuilder,
    fields: Vec<ResolvedField<'_>>,
    multipart: bool,
) -> Result<RequestBuilder, SendError> {
    if !multipart {
        let pairs: Vec<(&str, &str)> = fields
            .iter()
            .filter_map(|f| match &f.value {
                FieldValue::Text(text) => Some((f.name.as_str(), text.as_str())),
                FieldValue::File { .. } => None,
            })
            .collect();
        return Ok(builder.form(&pairs));
    }
    let mut form = Form::new();
    for ResolvedField { name, value } in fields {
        form = match value {
            FieldValue::Text(text) => form.text(name, text),
            FieldValue::File {
                file_name,
                data,
                mime_type,
            } => {
                let data = data.ok_or_else(|| SendError::MissingFile(name.clone()))?;
                form.part(name, file_part(data, file_name, mime_type)?)
            }
        };
    }
    Ok(builder.multipart(form))
}

fn file_part(
    data: &str,
    file_name: Option<&str>,
    mime_type: Option<&str>,
) -> Result<Part, SendError> {
    let part = Part::bytes(general_purpose::STANDARD.decode(data)?)
        .file_name(file_name.unwrap_or("file").to_owned());
    match mime_type {
        Some(mime) => part.mime_str(mime).map_err(SendError::Mime),
        None => Ok(part),
    }
}

#[cfg(test)]
mod multipart_tests {
    use super::*;
    use fetchrelay_core::domain::collection::SavedRequest;
    use fetchrelay_core::domain::request::{BodyType, FormField, FormFieldType, KeyValue};

    #[test]
    fn text_only_multipart_uses_a_generated_boundary() {
        let mut request = SavedRequest::new_in("c".into(), "Upload".into());
        request.url = "https://example.com/upload".into();
        request.body_type = BodyType::FormData;
        request.form_data_fields.push(FormField {
            description: String::new(),
            id: "f".into(),
            key: "name".into(),
            value: "test".into(),
            field_type: FormFieldType::Text,
            enabled: true,
            file_name: None,
            file_data: None,
            mime_type: None,
        });
        request.headers.push(KeyValue {
            id: "h".into(),
            key: "Content-Type".into(),
            value: "multipart/form-data".into(),
            enabled: true,
        });
        let built = build(&Client::new(), request.resolve(None)).unwrap();
        let content_type = built
            .request
            .headers()
            .get(CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap();
        assert!(content_type.starts_with("multipart/form-data; boundary="));
    }
}
