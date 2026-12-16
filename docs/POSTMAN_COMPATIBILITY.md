# Postman scripts and variables

This fork adds a limited Postman JavaScript compatibility layer. It runs in an
isolated QuickJS context per script, with a 32 MiB heap limit and a two-second
execution deadline. It has no filesystem or network APIs. Rustman's original
scripting language remains available.

## Using scripts

Import the original Postman collection JSON again to bring in its events.
Collection, folder and request scripts are combined in that order for each
phase. They are copied into each request at import time, so editing one copy
does not update its siblings. Export writes the combined scripts as request
events. Existing imports made before this change do not contain the events.

In the Scripts tab, JavaScript containing `pm.` or `console.` is recognized
automatically. For JavaScript without those names, start with
`// @postman-js` on its own line. Select an environment before writing
environment variables.

Pre-request example

```javascript
pm.variables.set("traceId", pm.variables.replaceIn("{{$guid}}"));
pm.request.headers.upsert({key: "X-Trace-Id", value: pm.variables.get("traceId")});
```

Post-response example

```javascript
pm.test("status is 200", () => pm.expect(pm.response.code).to.equal(200));
pm.test("has a token", () => {
  const data = pm.response.json();
  pm.expect(data).to.have.property("token");
  pm.environment.set("token", data.token);
});
```

## Postman variable model

Postman resolves names from the narrowest available scope. From broadest to
narrowest these are global, collection, environment, data and local. The
selected environment can change independently of the collection. Data comes
from CSV or JSON during a run. Local variables override the other scopes for
the duration of a request or collection run. Dynamic variables such as
`{{$guid}}` generate values at substitution time. Vault secrets have a
separate permission-controlled API.

`pm.variables.get` resolves the closest scope, `set` creates a local value,
and `replaceIn` expands placeholders in a string. Explicit APIs include
`pm.globals`, `pm.collectionVariables`, `pm.environment` and read-only
`pm.iterationData`. Scope APIs provide operations such as get, set, has,
unset, clear and toObject where applicable. Environment, collection and
global updates can persist in their respective scopes. Values can be
sensitive and shared values have separate synchronization semantics.

## What this fork currently implements

- `pm.environment` get, has, set, unset, clear, toObject and replaceIn.
  Writes require an active environment and are saved using Rustman's existing
  environment store.
- `pm.variables` get, has, set, unset, toObject and replaceIn. Local values
  override the active environment during substitution and are passed from
  pre-request to post-response for the same send. They are not saved.
- `{{$guid}}`, `{{$randomUUID}}`, `{{$timestamp}}` and `{{$randomInt}}`
  in request templates. JavaScript replaceIn also supports `$isoTimestamp`.
- Synchronous `pm.test`, a subset of Chai-style `pm.expect`, console logging,
  response code, text, JSON and headers, and basic status/JSON assertions.
- Request header lookup and upsert, and raw body updates.

## Remaining compatibility gaps

This layer does not implement persistent global or collection scopes,
iteration data, Vault, most dynamic variables, full Chai semantics, the
Postman Collection SDK, `pm.sendRequest`, asynchronous scripts, package
imports, cookies APIs or execution control such as `pm.execution`.
Imported collection variables still become a separate Rustman environment.
They must be available in the active environment to resolve alongside other
values. The importer does not preserve the original script hierarchy.
Environment values are strings in Rustman. Postman cloud synchronization,
shared/local values, secret masking and Vault semantics are not reproduced.

Only one Rustman environment can be active at a time. To use imported
collection variables together with an existing environment, copy the needed
values into the active environment. A local value overrides a matching
environment value for the current send.

The compatibility layer is intended for migration and needs validation against
your own scripts before relying on it in production.

## Migration notes

Postman distinguishes a variable's value, enabled state and sensitivity.
Disabled variables do not participate in resolution. Marking a value as
sensitive masks it in the interface and does not replace access controls.
Postman's shared value can be available to cloud execution and collaborators,
while a local value is used in the local client. Review exported JSON for
secrets before sharing it.

Use `pm.variables.get("name")` when the script should follow scope precedence.
Use `pm.environment.get("name")` when it must read the selected environment
specifically. Use `pm.variables.set` for a temporary override and
`pm.environment.set` for a value intended to survive the request. In this fork
values are stored as strings, with objects serialized as JSON. Parse a JSON
value explicitly when reading it back.

For example, a login response can save a token in the environment and a
later request can reference `{{token}}` in its Authorization header. A local
override with the same name takes precedence for that send. In Postman,
collection-run data may override the environment too. That data scope is
currently unavailable in this fork.

Postman runs pre-request scripts before sending and post-response scripts
after receiving a response. Collection and folder scripts run before the
request's script in each phase. In Postman, collection runners can carry
local values across requests in a run. This fork currently carries them only
across the phases of one send.

## References

- [Postman variable scopes](https://learning.postman.com/docs/use/send-requests/variables/variables/)
- [Postman pm variables API](https://learning.postman.com/docs/tests-and-scripts/write-scripts/postman-sandbox-reference/pm-variables)
- [Postman variable usage](https://learning.postman.com/latest-v-12/docs/use/send-requests/variables/use-variables)
- [Postman sandbox reference](https://learning.postman.com/docs/tests-and-scripts/write-scripts/postman-sandbox-reference/overview/)
- [Postman execution API](https://learning.postman.com/docs/tests-and-scripts/write-scripts/postman-sandbox-reference/pm-execution)
- [Postman dynamic variables](https://learning.postman.com/docs/tests-and-scripts/write-scripts/variables-list/)
- [Postman request API](https://learning.postman.com/docs/tests-and-scripts/write-scripts/postman-sandbox-reference/pm-send-request)
