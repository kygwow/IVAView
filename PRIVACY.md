# IVA View privacy policy

IVA View processes images and arrays locally. It does not send telemetry, upload files for decoding or submit crash reports automatically.

## Files and diagnostics

- Settings, including favorite folder names and paths, are saved in the current user's profile. Opening an image from a ZIP can create a temporary local copy. Opening a file on a network share or in a synced folder may involve your file provider.
- Local session logging is enabled by default. At startup the viewer removes older session logs to keep up to ten sessions within fourteen days. Errors can contain file paths or other sensitive information.
- In **Settings → About**, use **Open local logs** to inspect or delete logs. Turn off **Record local logs on next launch** to stop future logging. Disabling logging leaves existing logs subject to the same cleanup.
- If you choose to open a file in IVA Analysis, the viewer passes its path to the separately installed local application.

## Network requests and sharing

**Check for updates** sends one HTTPS request to GitHub for the public release list when you click it. GitHub receives connection information such as your IP address and the `IVAView` user agent. The request excludes images, file paths, logs and GitHub credentials. Checks are manual. In the Windows installed edition, choosing Download requests the selected setup file from GitHub and its asset host. IVA View checks the SHA-256 digest reported by GitHub. Installation requires a separate Install and restart action. No files are uploaded.

The GitHub and lab website links open in your browser. The destination receives the usual browser request information. See the [GitHub privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) and the [lab website](https://iilab.io/).

[GitHub issues](https://github.com/kygwow/IVAView/issues) are public. Remove names, private paths, metadata and unpublished research data before posting a screenshot, diagnostic log or sample file.
