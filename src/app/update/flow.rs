//! Edit and run a collection's API flow in an isolated variable scope.

use iced::{Task, widget::text_editor::Content};
use fetchrelay_core::{
    domain::{
        environment::AppEnvironment,
        model::{Request, Scripts},
    },
    flow::{Plan, PlanStep, extract},
    run::{Runner, SendOptions},
};
use fetchrelay_http::ReqwestTransport;
use tokio_util::sync::CancellationToken;

use crate::{
    app::{AppState, scripting},
    message::{FlowMsg, Message},
    state::flow::{FlowResult, FlowState},
};

pub(super) fn handle(state: &mut AppState, msg: FlowMsg) -> Task<Message> {
    match msg {
        FlowMsg::Open(id) => {
            let Some(collection) = state.collections.iter().find(|c| c.id == id) else {
                return Task::none();
            };
            let tree = crate::app::tree::collection_from_state(state, collection);
            let requests = tree.all_requests();
            let mut names = std::collections::HashMap::new();
            for request in &requests {
                *names.entry(request.name.as_str()).or_insert(0usize) += 1;
            }
            let plan = Plan {
                steps: requests
                    .iter()
                    .map(|r| PlanStep {
                        request: if names.get(r.name.as_str()) == Some(&1) {
                            r.name.clone()
                        } else {
                            r.id.clone()
                        },
                        expect_status: Vec::new(),
                        extract: Default::default(),
                    })
                    .collect(),
                stop_on_failure: true,
            };
            state.flow = Some(FlowState {
                session: uuid::Uuid::new_v4().to_string(),
                collection_id: id,
                editor: Content::with_text(&serde_json::to_string_pretty(&plan).unwrap()),
                running: None,
                results: Vec::new(),
                error: None,
            });
            state.sidebar.context_menu = None;
        }
        FlowMsg::Close => state.flow = None,
        FlowMsg::Edited(action) => {
            if let Some(flow) = &mut state.flow {
                if action.is_edit() {
                    flow.results.clear();
                    flow.error = None;
                }
                flow.editor.perform(action);
            }
        }
        FlowMsg::Cancel => {
            if let Some(flow) = &mut state.flow {
                if let Some((_, token)) = flow.running.take() {
                    token.cancel();
                }
                flow.error =
                    Some("Flow cancelled. Requests already sent cannot be recalled.".into());
            }
        }
        FlowMsg::Run => return run(state),
        FlowMsg::Finished { run_id, results } => {
            if let Some(flow) = &mut state.flow
                && flow.running.as_ref().is_some_and(|(id, _)| id == &run_id)
            {
                flow.running = None;
                flow.results = results;
            }
        }
        FlowMsg::Load => {
            let Some(session) = state.flow.as_ref().map(|f| f.session.clone()) else {
                return Task::none();
            };
            return Task::perform(
                async move {
                    let Some(file) = rfd::AsyncFileDialog::new()
                        .add_filter("JSON", &["json"])
                        .set_title("Open API flow")
                        .pick_file()
                        .await
                    else {
                        return Ok(None);
                    };
                    let bytes = crate::services::files::read_capped(
                        file.path(),
                        crate::consts::IMPORT_FILE_LIMIT,
                    )
                    .await
                    .map_err(|e| e.describe(&file.file_name(), crate::consts::IMPORT_FILE_LIMIT))?;
                    String::from_utf8(bytes)
                        .map(Some)
                        .map_err(|e| e.to_string())
                },
                move |result| Message::Flow(FlowMsg::Loaded { session, result }),
            );
        }
        FlowMsg::Loaded { session, result } => {
            if let Some(flow) = state.flow.as_mut().filter(|f| f.session == session) {
                match result {
                    Ok(Some(text)) => match serde_json::from_str::<Plan>(&text) {
                        Ok(_) => {
                            flow.editor = Content::with_text(&text);
                            flow.error = None;
                            flow.results.clear();
                        }
                        Err(e) => flow.error = Some(format!("Invalid flow: {e}")),
                    },
                    Err(e) => flow.error = Some(e),
                    Ok(None) => {}
                }
            }
        }
        FlowMsg::Save => {
            let Some(flow) = &state.flow else {
                return Task::none();
            };
            let text = flow.editor.text();
            if let Err(e) = serde_json::from_str::<Plan>(&text) {
                state.flow.as_mut().unwrap().error = Some(format!("Invalid flow: {e}"));
                return Task::none();
            }
            let session = flow.session.clone();
            return Task::perform(
                async move {
                    let Some(file) = rfd::AsyncFileDialog::new()
                        .add_filter("JSON", &["json"])
                        .set_file_name("flow.json")
                        .set_title("Save API flow")
                        .save_file()
                        .await
                    else {
                        return Ok(None);
                    };
                    let path = file.path().to_path_buf();
                    let display = path.display().to_string();
                    tokio::task::spawn_blocking(move || {
                        super::import::write_atomically(&path, text.as_bytes())
                    })
                    .await
                    .map_err(|e| e.to_string())?
                    .map_err(|e| e.to_string())?;
                    Ok(Some(display))
                },
                move |result| Message::Flow(FlowMsg::Saved { session, result }),
            );
        }
        FlowMsg::Saved { session, result } => {
            if let Some(flow) = state.flow.as_mut().filter(|f| f.session == session) {
                match result {
                    Ok(Some(path)) => {
                        flow.error = None;
                        state.status_message = Some(format!("Flow saved to {path}"));
                    }
                    Err(e) => flow.error = Some(e),
                    Ok(None) => {}
                }
            }
        }
    }
    Task::none()
}

fn run(state: &mut AppState) -> Task<Message> {
    let Some(flow) = &state.flow else {
        return Task::none();
    };
    if flow.running.is_some() {
        return Task::none();
    }
    let collection = flow.collection_id.clone();
    let plan =
        serde_json::from_str::<Plan>(&flow.editor.text()).map_err(|e| format!("Invalid flow: {e}"));
    let requests: Vec<_> = state
        .requests
        .get(&collection)
        .into_iter()
        .flatten()
        .collect();
    let resolved = plan.and_then(|p| p.resolve(&requests)).map(|steps| {
        steps
            .into_iter()
            .map(|step| {
                (
                    step.request.clone(),
                    step.expected,
                    step.extract,
                    step.stop_on_failure,
                )
            })
            .collect::<Vec<_>>()
    });
    let steps = match resolved {
        Ok(steps) => steps,
        Err(e) => {
            state.flow.as_mut().unwrap().error = Some(e);
            return Task::none();
        }
    };
    let client = match state.http() {
        Ok(client) => client.clone(),
        Err(e) => {
            state.flow.as_mut().unwrap().error = Some(e);
            return Task::none();
        }
    };
    let options = SendOptions {
        timeout: state.request_timeout(),
        ..Default::default()
    };
    let global = Scripts {
        pre_request: state.global_pre_request_editor.text(),
        test: state.global_test_editor.text(),
    };
    let mut scopes = scripting::scopes(state, &collection);
    let mut env: Option<AppEnvironment> = state.active_env().cloned();
    let run_id = uuid::Uuid::new_v4().to_string();
    let cancel = CancellationToken::new();
    let flow = state.flow.as_mut().unwrap();
    flow.running = Some((run_id.clone(), cancel.clone()));
    flow.results.clear();
    flow.error = None;
    Task::perform(
        async move {
            let runner = Runner::new(ReqwestTransport::new(client), options);
            let mut locals = Vec::new();
            let mut results = Vec::new();
            for (request, expected, pointers, stop) in steps {
                let run = tokio::select! {
                    biased;
                    _ = cancel.cancelled() => break,
                    run = runner.run_with_scopes_and_locals(&fetchrelay_script::Engine, &global, Request::from(request.clone()), env.as_mut(), &scopes, &locals) => run,
                };
                let updated = if run.response.is_some() {
                    &run.tests
                } else {
                    &run.pre_request
                };
                scopes = updated.scopes.clone();
                locals.clone_from(&updated.locals);
                let status = run.response.as_ref().map_or(0, |r| r.status);
                let mut detail = run
                    .pre_request
                    .error
                    .clone()
                    .or(run.tests.error.clone())
                    .or_else(|| run.response.as_ref().and_then(|r| r.error.clone()));
                let tests_pass = run.tests.tests.iter().all(|t| t.passed);
                let status_pass = if expected.is_empty() {
                    (100..400).contains(&status)
                } else {
                    expected.contains(&status)
                };
                let mut passed = detail.is_none() && status_pass && tests_pass;
                if passed && !pointers.is_empty() {
                    match run
                        .response
                        .as_ref()
                        .ok_or_else(|| "flow extraction requires a response".to_owned())
                        .and_then(|r| extract(&r.body, &pointers))
                    {
                        Ok(values) => {
                            for (key, value) in values {
                                locals.retain(|(name, _)| name != &key);
                                locals.push((key, value));
                            }
                        }
                        Err(e) => {
                            passed = false;
                            detail = Some(e);
                        }
                    }
                }
                if !passed && detail.is_none() {
                    detail = Some(if !tests_pass {
                        "A test failed".into()
                    } else {
                        "Unexpected HTTP status".into()
                    });
                }
                results.push(FlowResult {
                    name: request.name,
                    status,
                    passed,
                    detail,
                });
                if !passed && stop {
                    break;
                }
            }
            results
        },
        move |results| Message::Flow(FlowMsg::Finished { run_id, results }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::collection::{Collection, SavedRequest};
    use crate::test_support::{TempDir, serve_once};

    fn dispatch(state: &mut AppState, msg: FlowMsg) {
        let task = crate::app::update::update(state, Message::Flow(msg));
        crate::app::settle(state, task);
    }

    #[test]
    fn desktop_flow_validates_before_sending_and_shows_results() {
        let dir = TempDir::new("desktop-flow");
        let mut state = crate::app::boot::load(dir.path().to_path_buf());
        let collection = Collection::new("API".into());
        let id = collection.id.clone();
        let (base, server) = serve_once(
            b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"id\":1234}"
                .to_vec(),
        );
        let mut request = SavedRequest::new_in(id.clone(), "Read".into());
        request.url = format!("{base}/items");
        state.collections.push(collection);
        state.requests.insert(id.clone(), vec![request]);
        dispatch(&mut state, FlowMsg::Open(id));
        let flow = state.flow.as_mut().unwrap();
        flow.editor = Content::with_text(r#"{"steps":[{"request":"Missing"}]}"#);
        dispatch(&mut state, FlowMsg::Run);
        assert!(
            state
                .flow
                .as_ref()
                .unwrap()
                .error
                .as_deref()
                .unwrap()
                .contains("not found")
        );
        state.flow.as_mut().unwrap().editor = Content::with_text(
            r#"{"steps":[{"request":"Read","expect_status":[200],"extract":{"id":"/id"}}]}"#,
        );
        dispatch(&mut state, FlowMsg::Run);
        let flow = state.flow.as_ref().unwrap();
        assert!(flow.error.is_none());
        assert_eq!(flow.results.len(), 1);
        assert!(flow.results[0].passed);
        assert!(server.join().unwrap().starts_with("GET /items "));
    }
}
