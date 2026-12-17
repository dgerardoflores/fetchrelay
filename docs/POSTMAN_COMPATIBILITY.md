# Postman scripts and variables

This fork runs Postman-style JavaScript in QuickJS. FetchRelay's original
scripting language remains available. Import the original Postman collection
JSON again to recover events and collection variables from older imports.

## Variables

The resolution order from lowest to highest priority is global, collection,
environment, iteration data and local. `pm.variables.get` resolves the highest
priority value. `pm.variables.set` creates a local value.

- `pm.globals` and `pm.collectionVariables` support get, has, set, unset,
  clear, toObject and replaceIn. Changes persist in the app's SQLite workspace.
- `pm.environment` supports the same methods. Writes require an active
  environment.
- `pm.iterationData` provides read-only get, has and toObject. The CLI accepts
  `--iteration-data rows.json` or a CSV file. JSON must contain an array of
  objects. CSV uses its first row as the header.
- `pm.variables` supports get, has, set, unset, toObject and replaceIn.
  Local values last for one GUI send or the entire CLI collection run.
- Templates support `{{$guid}}`, `{{$randomUUID}}`, `{{$timestamp}}` and
  `{{$randomInt}}`. JavaScript replaceIn also supports `$isoTimestamp`.

Collection variables now remain with their collection. Older imports may
have created a separate environment for them. Reimport the original JSON
or migrate those values into the collection with a script. Globals and
collection variables can be edited through scripts. A dedicated graphical
editor is still absent. CLI changes are carried through the run in memory
and do not write back to the app database.

## Scripts

Use the Scripts tab for pre-request and post-response code. Scripts containing
`pm.` or `console.` are recognized automatically. For other JavaScript,
start with `// @postman-js` on its own line. Collection, folder and request
events are combined in that order at import time. Editing an imported copy
does not update its siblings.

```javascript
pm.globals.set("baseUrl", "https://example.com");
pm.collectionVariables.set("version", "v1");
const response = await pm.sendRequest("{{baseUrl}}/health");
pm.test("healthy", () => pm.expect(response.code).to.equal(200));
```

`pm.sendRequest` accepts a URL or an object with URL, method, headers and
raw body. It supports promises, await and callbacks. Responses expose code,
status, responseTime, headers, text and json. Up to 16 requests may be
started per script. Each has a 15-second HTTP timeout, a 10 MB response
limit and up to five redirects. A script has a 30-second overall wait limit
and a three-second JavaScript execution budget between network waits.

`pm.expect` uses Chai 4.5.0. Synchronous and asynchronous `pm.test`
callbacks are supported. The sandbox also exposes console logging, basic
request header and raw body updates, and response helpers.

## Limitations and security

Scripts can send HTTP requests to URLs they specify. The script HTTP client
uses its own default TLS and proxy settings. The desktop app currently runs
scripts on the UI thread, so network waits can temporarily freeze the
interface. Review imported scripts before running them.

The Postman Collection SDK, Postman-specific Chai plugins such as jsonSchema,
package imports, cookies APIs, execution control, Vault, cloud sync and
Postman's shared/local secret handling remain unavailable. Variables in
persistent scopes are stored as strings. Exports omit collection variable
values unless the export includes secrets. Review exported scripts for
embedded secrets.

Chai is distributed under the MIT license in
`crates/fetchrelay-script/vendor/chai/LICENSE`.

## References

- [Postman variable scopes](https://learning.postman.com/docs/use/send-requests/variables/variables/)
- [Postman pm variables API](https://learning.postman.com/docs/tests-and-scripts/write-scripts/postman-sandbox-reference/pm-variables)
- [Postman sendRequest](https://learning.postman.com/docs/tests-and-scripts/write-scripts/postman-sandbox-reference/pm-send-request/)
- [Postman sandbox](https://learning.postman.com/docs/tests-and-scripts/write-scripts/postman-sandbox-reference/overview/)
