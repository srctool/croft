---
tags: [croft, sprouts, api]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 03 - Pollen

> [!TIP]
> **Development docs**
> This note is the summary. The development-ready docs (requirements, architecture, protocol, UI specification, development, roadmap, decisions) are in Pollen.

> [!NOTE]
> **One sentence**
> **Pollen**, the API testing sprout: a Postman-style client for testing backends from inside the project, with requests saved as plain files in the open project, so the team commits and reviews them with the code.

Focusing it in the dock shows collections, request tabs, responses and environments ([Container](../01%20-%20Foundations/07%20-%20Container.md)).

**Postman's and Bruno's way of working, in Croft's look.** The layout and functions follow what people already know from those two tools (a collection tree, a method and URL bar with Send, request tabs, a response pane), with Bruno's plain files in the project. It's drawn with Camouflage in One Dark like every srctool sprout (ADR-38), not with either product's own design or branding ([ADR-39](../03%20-%20Project/02%20-%20Decisions.md)).

## Layout

```
┌ dock ┬ side ─────────────┬ main ─────────────────────────────────────────────┐
│      │ [Local ▾] env     │ tabs:  GET Login  ×   POST Create order  ×   +     │
│      │ ── Collections ── │ [POST ▾] [ {{baseUrl}}/orders              ] [Send]│
│      │ ▾ auth            │ Params  Headers 3  Body  Auth  Vars  Settings      │
│      │   POST Login      │ ┌ key-value table / body editor ────────────────┐ │
│      │ ▾ orders          │ └───────────────────────────────────────────────┘ │
│      │   GET  List       │ ── response ── 201 Created · 182 ms · 1.2 KB ──── │
│      │   POST Create  ●  │ Body  Headers  Cookies  Timeline   [Pretty ▾]     │
│      │ ── History ────── │ { "id": "ord_42", … }                             │
└──────┴───────────────────┴───────────────────────────────────────────────────┘
```

| Area | Holds |
|---|---|
| **Side** (replaces the file tree) | environment picker at the top; **Collections**: the project's `api/` folders and requests as a tree, each request with a colored method label; **History** of sent requests for this project |
| **Request tabs** | one per open request; a dot marks unsaved changes |
| **Request bar** | method menu, URL field that highlights `{{variables}}` and shows their value on hover, **Send** (primary), Save |
| **Request tabs below the bar** | Params, Headers, Body, Auth, Vars (request variables), Settings (timeout, redirects, TLS); counts on tabs that have entries |
| **Key-value tables** | Params and Headers: a row per entry with an on/off checkbox, key, value, description; bulk edit as text |
| **Body editor** | none, JSON, form, multipart, raw, file; CodeMirror for JSON and raw, with formatting |
| **Response pane** | below the request, or beside it (toggle); status badge colored by class (2xx green, 4xx yellow, 5xx red), time and size; tabs Body (Pretty with folding, Raw, Preview for HTML and images), Headers, Cookies, Timeline (redirects, timing) |

**Method colors** (One Dark): GET green `#98c379`, POST yellow `#e5c07b`, PUT blue `#61afef`, PATCH purple `#c678dd`, DELETE red `#e06c75`, others gray.

## Functions

| Function | Part | When |
|---|---|---|
| Send, save, duplicate, rename, move requests and folders | `requests` | 1.0 |
| Environments: variables per environment, switch from the side, secrets in the keychain | `environments` | 1.0 |
| Auth: bearer, basic, API key, OAuth 2 client credentials; inherited from the folder | `requests` | 1.0 |
| History per project; resend from history | `requests` | 1.0 |
| Cookies jar per environment | `requests` | 1.0 |
| Copy as curl / fetch; paste a curl command as a new request | `requests` | 1.0 |
| Import Postman collections, OpenAPI, curl; export as curl | `import` | 1.0 |
| Assertions on the response (status, JSON path, time) | `tests` | later |
| Scripts before and after a request | `scripts` | later |
| Collection runner with data files | `runner` | later |
| GraphQL, WebSocket, gRPC | `protocols` | later |
| Mock servers | | later |

## Parts

| Part | Default | Gives |
|---|---|---|
| `requests` | required | collections, request editor, send, history, cookies, auth, copy as curl |
| `environments` | on | environments and variables, secrets per environment |
| `import` | off | import from Postman, OpenAPI and curl |
| `tests`, `scripts`, `runner`, `protocols` | later | as in Functions |

## Scope

| In (1.0) | Later |
|---|---|
| HTTP requests: method, URL, headers, query, body (JSON, form, multipart, raw) | GraphQL, WebSocket, gRPC |
| collections as folders of request files in the repo | collection runner with data files |
| environments and variables; secrets kept in the keychain, not in files | mock servers |
| auth helpers: bearer, basic, API key, OAuth 2 client credentials | scripting before and after requests |
| response view: status, time, size, headers, pretty body | |
| history per project | |
| import: Postman collection, OpenAPI, curl | |

## Storage

Requests are files, so they live in Git and review in Graft like code:

```
api/
├── pollen.toml        collection settings
├── env/
│   ├── local.toml        variables (no secrets)
│   └── staging.toml
└── auth/
    └── login.http
```

`.http` is the format used by JetBrains and VS Code's REST Client, so the files are readable without Croft. Bruno is a reference for the plain-files approach. **Decided:** `.http` for requests, TOML for environments and collection settings (ADR-32).

## Contributions

| Kind | Items |
|---|---|
| Views | `collection` (side), `http-request` view type (main) |
| Openers | `*.http` |
| Commands | `api.send`, `api.newRequest`, `api.import` |
| Context actions | "Open in Pollen" on OpenAPI files |
| Sidecar | not needed: requests go through the host's `http` |
| Permissions | `fs` project; `network` hosts approved once per project; `secrets` per environment |

Network permission is the hard part: an API tester must reach hosts it can't know at install time. **Decided** (ADR-32): the sprout declares `network = ["user-approved"]`; the first request to a new host asks once **per host per project** ("Allow api.example.com for this project?"), and the answer is remembered in the project's trust. `localhost` and `127.0.0.1` are allowed without asking.

## Open questions

- [x] `.http` files for requests, TOML for environments (2026-11-26, ADR-32).
- [x] Ask once per host per project, remembered in the project's trust; `localhost` allowed (2026-11-26, ADR-32).
