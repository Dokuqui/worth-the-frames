# Security policy

## Supported versions

The project has no releases yet. Security fixes apply to the `main` branch.

## Reporting a vulnerability

Please do **not** open a public issue for a vulnerability.

Use GitHub's private vulnerability reporting: open the repository's **Security** tab and choose **Report a vulnerability**. Include what you found, how to reproduce it and what you think the impact is.

You can expect an acknowledgement, and then updates as the issue is investigated. Please allow time for a fix before disclosing the issue publicly.

## Scope

Areas of particular interest:

- Parsing of untrusted files: pack manifests, zip archives and timing CSV files.
- Anything that could make the web app send data off the user's machine. The app is designed to make no network requests with user data.
- Leaks of personal data, such as file paths or process names, in exported reports.
