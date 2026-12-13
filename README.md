<h1 align="center">Httpie Desktop - API Client and Request Composer for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a65c2?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><i>Httpie Desktop - HTTP client, GraphQL client, API testing, environment variables</i></p>

<p align="center"><img src="./assets/cover.png" alt="Httpie Desktop on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Setup and Launch</h2>

<p align="center">
  <a href="https://anil-lopez35.github.io/httpie-desktop/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Httpie Desktop

Httpie Desktop is a graphical API client from HTTPie that composes and sends HTTP, REST, and GraphQL requests. It manages environment variables, organizes requests into workspaces, and displays formatted responses for inspection without leaving the app.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1.6 GHz dual-core | 2.5 GHz quad-core |
| RAM | 4 GB | 8 GB |
| Network | Active internet connection for remote requests | Wired or stable Wi-Fi |
| Storage | 300 MB free space | 1 GB free space |
| Product specific | HTTPie account for cloud sync | HTTPie account with team workspace |

## Recipes
​
### Recipe 1: Send a First GET Request

Quickly fire a request against a public endpoint and read the response.

1. Open Httpie Desktop and click **New Request** in the sidebar.
2. Set the method dropdown to **GET** and enter `https://httpbin.org/get` in the URL bar.
3. Click **Send** and read the formatted JSON in the response pane.

**Gotcha:** The default environment may inject headers you forgot about, so check the Headers tab before blaming the server.

### Recipe 2: Create and Switch Environment Variables

Keep base URLs and tokens out of every request by using environments.

1. Open the **Environments** panel from the left sidebar and click **New Environment**.
2. Add a variable named `base_url` with your API host and a `token` variable with your secret.
3. In a request URL, type `{{base_url}}/users` and reference `{{token}}` in an Authorization header.
4. Use the environment selector at the top to switch between staging and production.

**Gotcha:** Unset variables render literally as `{{name}}` in the sent request, so verify resolution in the Headers preview before sending.

### Recipe 3: Compose a GraphQL Query

Send a GraphQL operation with variables and inspect the returned data.

1. Create a new request, set the method to **POST**, and enter your GraphQL endpoint URL.
2. Open the **Body** tab, choose **GraphQL**, and paste your query into the editor.
3. Add entries in the variables panel, for example `{"id": 42}`, and click **Send**.
4. Inspect the `data` and `errors` sections in the response pane.

**Gotcha:** A 200 status can still contain a populated `errors` array, so always read the response body rather than trusting the status code alone.

### Recipe 4: Save and Reuse a Request Collection

Group related requests so a whole workflow is one click away.

1. Right-click a workspace in the sidebar and choose **New Collection**.
2. Drag existing request tabs into the collection, or use **Save Request** on an open tab.
3. Rename individual requests by double-clicking their sidebar entry.
4. Reopen a saved request later by selecting it from the collection tree.

**Gotcha:** Deleting a collection removes every request inside it without a per-item prompt, so export first if the requests matter.

### Recipe 5: Import a cURL Command

Turn a copied cURL command into an editable request without retyping headers.

1. Copy a cURL command from documentation or a terminal.
2. In Httpie Desktop, open the **Import** dialog from the main menu and choose **cURL**.
3. Paste the command and confirm the import.
4. Review the generated method, URL, and headers, then click **Send**.
​
**Gotcha:** Shell quoting and line continuations can break parsing, so paste the command as a single line if the import fails.

### Recipe 6: Export a Request as Code

Share a reproducible request with a teammate who does not use Httpie Desktop.

1. Open the request you want to share and click the **Code** or **Generate Code** action.
2. Pick a target such as cURL, Python, or JavaScript from the language menu.
3. Copy the generated snippet to the clipboard.
4. Paste it into your README, ticket, or chat message.

**Gotcha:** Environment variables are rendered as literal values in exported code, so strip any secrets before sharing the snippet.

## FAQ

### How do I move my requests between two Windows machines?

Sign in with the same HTTPie account on both machines and let cloud sync populate your workspaces, or export collections and import them manually on the second machine.

### Can Httpie Desktop capture responses from a local server such as localhost:3000?

Yes. Enter the localhost URL directly, and confirm your local service is listening and not blocking requests from the desktop app through a firewall rule.

### Does the app support file uploads in multipart requests?

Yes. Set the method to POST, choose the multipart body type in the Body tab, and add fields with type file to attach local files.

### Where are my environments and history stored on disk?

Data lives in your Windows user profile under the HTTPie application data folder, and signing in syncs it to your account so a reinstall restores your workspaces.

## Notes

Httpie Desktop is a product of HTTPie. Windows is a trademark of Microsoft Corporation. All other product names and logos referenced here belong to their respective owners.

<!-- m:2b58e02a0c -->

