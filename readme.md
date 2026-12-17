<p align="center">
  <img src="public/reqflow-logo.svg" alt="ReqFlow" width="180">
</p>

<h1 align="center">ReqFlow</h1>

<p align="center">
  Cliente de APIs de escritorio en Rust con interfaz nativa y scripts JavaScript estilo Postman.<br>
  Desktop API client built with Rust, a native interface and Postman-style JavaScript scripts.
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-Edition_2024-CE422B?logo=rust&logoColor=white">
  <img alt="iced" src="https://img.shields.io/badge/GUI-iced_0.14-44546A">
  <img alt="SQLite" src="https://img.shields.io/badge/Storage-SQLite-003B57?logo=sqlite&logoColor=white">
  <img alt="MIT" src="https://img.shields.io/badge/License-MIT-green">
</p>

<p align="center">
  <a href="#español">Español</a> · <a href="#english">English</a> ·
  <a href="./">Repositorio</a> ·
  <a href="docs/POSTMAN_COMPATIBILITY.md">Postman compatibility</a>
</p>

---

## Español

### Descripción

ReqFlow se centra en una experiencia de trabajo familiar para quienes usan Postman. Incluye ajustes visuales, temas claros y oscuros, y compatibilidad con una parte de la API de scripting `pm.*`. La aplicación utiliza Rust e iced para la interfaz y SQLite para guardar el espacio de trabajo local.

### Características principales

| Área | Funcionalidad |
| --- | --- |
| Peticiones | HTTP, WebSocket, parámetros, headers, body y autenticación |
| Colecciones | Carpetas, historial, pestañas y búsqueda de comandos |
| Importación | Postman, OpenAPI, cURL, HTTPie y formato ReqFlow |
| Variables | Ámbitos global, colección, entorno, datos de iteración y local |
| Scripts | Pre-request, post-response, `pm.test`, `pm.expect` y `pm.sendRequest` |
| Git | Historial, ramas, cambios y sincronización de colecciones |
| CLI | Ejecución de colecciones desde terminal y CI |
| Idioma | Interfaz en español e inglés |

### Idioma

En **Ajustes → General → Idioma de la interfaz**, selecciona **Español** o **English**. El cambio se aplica al instante y se conserva al reiniciar. Los nombres de tus colecciones, las solicitudes y el código de los scripts se mantienen sin cambios.

### Requisitos e instalación

- Rust estable 1.88 o superior y Cargo.
- CMake y un compilador C. En macOS, instala las herramientas de línea de comandos de Xcode.
- En Linux, consulta las [dependencias del sistema](docs/DEVELOPMENT.md#toolchain).

```bash
git clone <repository-url>
cd reqflow
cargo run
```

Para compilar la aplicación y la CLI en modo release:

```bash
cargo build --release
cargo build --release -p reqflow-cli
```

Los ejecutables quedan en `target/release/`. Para una instalación gestionada manualmente, `cargo build --release --no-default-features` excluye el actualizador integrado.

### Actualizaciones y datos existentes

ReqFlow reutiliza la base de datos de Rustman si todavía no existe una base de datos de ReqFlow. Conserva el archivo y su bloqueo para evitar escrituras simultáneas. Para publicar actualizaciones propias, compila con `REQFLOW_RELEASE_REPOSITORY=owner/repo`. Sin esa configuración, la comprobación de versiones queda deshabilitada.

### Scripts y variables

En la pestaña **Scripts**, puedes escribir JavaScript compatible con las funciones implementadas de `pm`:

```javascript
// Pre-request
pm.environment.set("baseUrl", "https://example.com");
```

```javascript
// Post-response
pm.test("Respuesta correcta", () => {
  pm.expect(pm.response.code).to.equal(200);
});
```

Los valores se resuelven de menor a mayor prioridad en este orden:

`global → collection → environment → iteration data → local`

Las escrituras de entorno requieren un entorno activo. Los datos de iteración se proporcionan mediante la CLI. Los ámbitos persistentes guardan valores como cadenas. La [guía de compatibilidad](docs/POSTMAN_COMPATIBILITY.md) documenta las funciones disponibles y las limitaciones, incluidos Vault, cookies y plugins de Postman.

### Ejecutar colecciones

```bash
cargo run -p reqflow-cli -- run collection.json --var baseUrl=https://example.com
cargo run -p reqflow-cli -- run collection.json --env Development --iteration-data rows.csv --json
```

La CLI devuelve `0` si todo termina correctamente, `1` si falla una petición o prueba y `2` si no puede ejecutar la colección. Usa `cargo run -p reqflow-cli -- --help` para ver las opciones.

### Flujos de pruebas

En una colección, abre el menú y elige «Run API flow…» para editar, guardar y ejecutar un flujo.

La CLI ejecuta pasos en el orden indicado y puede extraer valores JSON para usarlos como variables en pasos posteriores. Guarda este ejemplo como `flow.json`.

```json
{
  "stop_on_failure": true,
  "steps": [
    {"request": "Login", "expect_status": [200], "extract": {"token": "/token"}},
    {"request": "Profile", "expect_status": [200]}
  ]
}
```

```sh
reqflow-cli run collection.json --flow flow.json --json
```

Usa `{{token}}` en la segunda petición. Los nombres deben ser únicos o puedes usar el ID. La extracción usa punteros JSON. Por defecto se detiene al fallar un paso. Con `stop_on_failure: false` continúa. Los planes se validan antes de enviar peticiones.

### Nix

```sh
nix build
nix develop
```

El paquete incluye `reqflow` y `reqflow-cli`.

### Desarrollo y seguridad

```bash
cargo test --workspace
```

El código de la interfaz vive en `src/` y las bibliotecas en `crates/`. Consulta la [guía de desarrollo](docs/DEVELOPMENT.md) para la arquitectura y las pruebas.

Los datos se guardan localmente. Revisa los scripts importados antes de ejecutarlos, ya que pueden enviar peticiones HTTP. Revisa también los valores sensibles antes de exportar o publicar colecciones.

---

## English

### Language

Choose **English** or **Español** under **Settings → General → Interface language**. The change applies immediately and is saved across restarts. Collection names, requests and script code remain unchanged.

### Overview

ReqFlow focuses on a familiar Postman-style workflow. It includes interface adjustments, light and dark themes, and support for a subset of the `pm.*` scripting API. The desktop interface uses Rust and iced, with SQLite for local workspace storage.

### Main features

| Area | Functionality |
| --- | --- |
| Requests | HTTP, WebSocket, parameters, headers, bodies and authentication |
| Collections | Folders, history, tabs and command search |
| Import | Postman, OpenAPI, cURL, HTTPie and ReqFlow formats |
| Variables | Global, collection, environment, iteration data and local scopes |
| Scripts | Pre-request, post-response, `pm.test`, `pm.expect` and `pm.sendRequest` |
| Git | History, branches, changes and collection synchronization |
| CLI | Run collections from the terminal and CI |

### Requirements and installation

- Stable Rust 1.88 or newer and Cargo.
- CMake and a C compiler. On macOS, install the Xcode command line tools.
- On Linux, see the [system dependencies](docs/DEVELOPMENT.md#toolchain).

```bash
git clone <repository-url>
cd reqflow
cargo run
```

Build the desktop app and CLI in release mode:

```bash
cargo build --release
cargo build --release -p reqflow-cli
```

Executables are written to `target/release/`. For a manually managed installation, `cargo build --release --no-default-features` excludes the built-in updater.

### Updates and existing data

ReqFlow reuses the Rustman database when no ReqFlow database exists yet. It retains the original database and lock to prevent simultaneous writes. Build with `REQFLOW_RELEASE_REPOSITORY=owner/repo` to enable checks for your own releases.

### Scripts and variables

Use the **Scripts** tab to write JavaScript with the supported `pm` functions:

```javascript
// Pre-request
pm.environment.set("baseUrl", "https://example.com");
```

```javascript
// Post-response
pm.test("Successful response", () => {
  pm.expect(pm.response.code).to.equal(200);
});
```

Values are resolved from lowest to highest priority:

`global → collection → environment → iteration data → local`

Environment writes require an active environment. The CLI supplies iteration data. Persistent scopes store values as strings. The [compatibility guide](docs/POSTMAN_COMPATIBILITY.md) describes supported functions and limitations, including Vault, cookies and Postman plugins.

### Run collections

```bash
cargo run -p reqflow-cli -- run collection.json --var baseUrl=https://example.com
cargo run -p reqflow-cli -- run collection.json --env Development --iteration-data rows.csv --json
```

The CLI returns `0` on success, `1` when a request or test fails, and `2` when nothing can be run. Use `cargo run -p reqflow-cli -- --help` for available options.

### API test flows

Open a collection’s menu and choose “Run API flow…” to edit, save and run a flow.

The CLI runs steps in order and can extract JSON values for later requests. Save this example as `flow.json`.

```json
{
  "stop_on_failure": true,
  "steps": [
    {"request": "Login", "expect_status": [200], "extract": {"token": "/token"}},
    {"request": "Profile", "expect_status": [200]}
  ]
}
```

```sh
reqflow-cli run collection.json --flow flow.json --json
```

Use `{{token}}` in the second request. Names must be unique, or use request IDs. Extraction uses JSON pointers. A failed step stops the flow by default. Set `stop_on_failure: false` to continue. Plans are validated before any requests are sent.

### Nix

```sh
nix build
nix develop
```

The package includes `reqflow` and `reqflow-cli`.

### Development and security

```bash
cargo test --workspace
```

The interface lives in `src/` and the libraries in `crates/`. See the [development guide](docs/DEVELOPMENT.md) for architecture and testing details.

Data is stored locally. Review imported scripts before running them because they can send HTTP requests. Review sensitive values before exporting or publishing collections.

---

## Proyecto original / Upstream

Basado en [Rustman](https://github.com/rust-man-org/rustman). Este fork mantiene la licencia [MIT](LICENSE).

Based on [Rustman](https://github.com/rust-man-org/rustman). This fork retains the [MIT license](LICENSE).
