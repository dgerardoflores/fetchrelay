<p align="center">
  <img src="docs/fetchrelay-logo.svg" alt="FetchRelay" width="96">
</p>

<h1 align="center">FetchRelay</h1>

<p align="center">
  <strong>Explora APIs. Comprueba respuestas. Crea flujos.</strong><br>
  <strong>Explore APIs. Check responses. Build flows.</strong>
</p>

<p align="center">
  <a href="https://dgerardoflores.github.io/fetchrelay/">Sitio web / Website</a> ·
  <a href="#español">Español</a> · <a href="#english">English</a> ·
  <a href="LICENSE">MIT</a>
</p>

<p align="center">
  <img alt="Rust 2024" src="https://img.shields.io/badge/Rust-2024-CE422B?logo=rust&logoColor=white">
  <img alt="Native UI with iced" src="https://img.shields.io/badge/UI-iced-44546A">
  <img alt="SQLite storage" src="https://img.shields.io/badge/Storage-SQLite-003B57?logo=sqlite&logoColor=white">
</p>

---

## Español

**FetchRelay** es un espacio de trabajo local para desarrollar y probar APIs. Combina una aplicación de escritorio nativa con una CLI para ejecutar colecciones y flujos desde la terminal o CI.

### Del primer request a un flujo repetible

1. **Explora** una API con solicitudes HTTP o conexiones WebSocket. Inspecciona el cuerpo, los encabezados y el estado de cada respuesta.
2. **Organiza** solicitudes en colecciones y carpetas. Reutiliza variables de entorno, colección y otros ámbitos.
3. **Automatiza** con scripts, pruebas y flujos que extraen valores de una respuesta para usarlos en el siguiente paso.
4. **Comparte** cambios de colecciones mediante Git y ejecuta los mismos escenarios con `fetchrelay-cli`.

### Capacidades

| Área | FetchRelay |
| --- | --- |
| Solicitudes | HTTP, WebSocket, autenticación, parámetros y cuerpos JSON, formulario, binario y GraphQL. |
| Espacio de trabajo | Colecciones, carpetas, pestañas, historial y almacenamiento local en SQLite. |
| Automatización | Scripts antes y después de enviar, pruebas y flujos con extracción mediante punteros JSON. |
| Terminal | Ejecución de colecciones y flujos, datos de iteración y salida JSON para CI. |
| Intercambio | Importación de OpenAPI y colecciones Postman, además de comandos cURL y HTTPie. |
| Interfaz | Español e inglés, temas claro y oscuro. |

### Primer inicio

La rama de desarrollo de FetchRelay está en [`codex/fetchrelay-pages`](../../tree/codex/fetchrelay-pages). Mientras se integra en la rama principal, clona el repositorio desde **Code** y cambia a esa rama.

~~~bash
git switch codex/fetchrelay-pages
cargo run --locked
~~~

Necesitas Rust 1.88 o posterior, Cargo, CMake y un compilador C. En macOS instala las herramientas de Xcode. Consulta las [dependencias de Linux y la guía de desarrollo](../../blob/codex/fetchrelay-pages/docs/DEVELOPMENT.md#toolchain).

Abre una solicitud **GET**, escribe `https://example.com` y pulsa **Send**. La respuesta aparecerá en el panel correspondiente.

Para ejecutar una colección guardada como `collection.json`

~~~bash
cargo run --locked -p fetchrelay-cli -- run collection.json --var baseUrl=https://example.com
~~~

### Variables y flujos

La prioridad de variables aumenta de **global → colección → entorno → datos de iteración → local**. En **Scripts** puedes usar JavaScript para preparar solicitudes y comprobar respuestas. FetchRelay admite un subconjunto de `pm.*` para interoperabilidad.

Consulta los [ejemplos compartidos](#examples--ejemplos) y la [referencia de compatibilidad](../../blob/codex/fetchrelay-pages/docs/POSTMAN_COMPATIBILITY.md).

---

## English

**FetchRelay** is a local workspace for developing and testing APIs. It combines a native desktop app with a CLI for running collections and flows from the terminal or CI.

### From a first request to a repeatable flow

1. **Explore** an API with HTTP requests or WebSocket connections. Inspect response bodies, headers and status codes.
2. **Organize** requests into collections and folders. Reuse variables across environments, collections and other scopes.
3. **Automate** with scripts, tests and flows that extract values from one response for the next step.
4. **Share** collection changes through Git and run the same scenarios with `fetchrelay-cli`.

### Capabilities

| Area | FetchRelay |
| --- | --- |
| Requests | HTTP, WebSocket, authentication, parameters and JSON, form, binary and GraphQL bodies. |
| Workspace | Collections, folders, tabs, history and local SQLite storage. |
| Automation | Pre-request and post-response scripts, tests and flows with JSON pointer extraction. |
| Terminal | Collection and flow runs, iteration data and JSON output for CI. |
| Interchange | OpenAPI and Postman collection imports, plus cURL and HTTPie commands. |
| Interface | Spanish and English, with light and dark themes. |

### Get started

The FetchRelay development branch is [`codex/fetchrelay-pages`](../../tree/codex/fetchrelay-pages). While it is being integrated into the default branch, clone the repository from **Code** and switch to that branch.

~~~bash
git switch codex/fetchrelay-pages
cargo run --locked
~~~

You need Rust 1.88 or newer, Cargo, CMake and a C compiler. On macOS, install the Xcode command line tools. See the [development guide and Linux dependencies](../../blob/codex/fetchrelay-pages/docs/DEVELOPMENT.md#toolchain).

Open a **GET** request, enter `https://example.com` and press **Send**. The response appears in the response pane.

To run a collection saved as `collection.json`

~~~bash
cargo run --locked -p fetchrelay-cli -- run collection.json --var baseUrl=https://example.com
~~~

### Variables and flows

Variable precedence increases from **global → collection → environment → iteration data → local**. In **Scripts**, use JavaScript to prepare requests and check responses. FetchRelay supports a subset of `pm.*` for interoperability.

See the [shared examples](#examples--ejemplos) and [compatibility reference](../../blob/codex/fetchrelay-pages/docs/POSTMAN_COMPATIBILITY.md).

---

## Examples / Ejemplos

A pre-request script can set a local value for the request. Un script previo puede definir un valor local para la solicitud.

~~~javascript
pm.variables.set("baseUrl", "https://example.com");
~~~

A post-response script can check the status. Un script posterior puede comprobar el estado.

~~~javascript
pm.test("Status 200", () => {
  pm.expect(pm.response.code).to.equal(200);
});
~~~

Save this plan as `flow.json`. The `Login` response must contain a `token` field, and `Profile` can use `{{token}}`. Guarda este plan como `flow.json`. La respuesta de `Login` debe incluir el campo `token`.

~~~json
{
  "stop_on_failure": true,
  "steps": [
    {"request": "Login", "expect_status": [200], "extract": {"token": "/token"}},
    {"request": "Profile", "expect_status": [200]}
  ]
}
~~~

~~~bash
cargo run --locked -p fetchrelay-cli -- run collection.json --flow flow.json --json
~~~

## Build and development / Compilación y desarrollo

~~~bash
cargo build --release --locked
cargo build --release --locked -p fetchrelay-cli
~~~

Executables are written to `target/release/`. Los ejecutables quedan en `target/release/`. Nix users can run `nix build` or `nix develop`.

The desktop app lives in `src/` and reusable libraries in `crates/`. La guía de desarrollo explica la arquitectura y las comprobaciones.

~~~bash
cargo test --workspace --locked
~~~

## Data and security / Datos y seguridad

Workspace data is stored locally. Review imported scripts and sensitive values before running scripts or sharing collections. Los scripts importados pueden enviar solicitudes HTTP. Revisa también los valores sensibles antes de compartir colecciones.

## License / Licencia

FetchRelay is distributed under the [MIT license](LICENSE). It originated from [Rustman](https://github.com/rust-man-org/rustman), and the original license notices are retained.

FetchRelay se distribuye bajo la [licencia MIT](LICENSE). Su origen es [Rustman](https://github.com/rust-man-org/rustman) y conserva los avisos de licencia originales.
