# Code signing policy

**Current status** — IVA View has applied to the [SignPath Foundation](https://signpath.org/terms). Windows Beta 1 and Beta 2 are unsigned. GitHub build attestations identify the build workflow and commit. They do not establish a Windows publisher identity.

If approved, the following credit will apply to Windows releases explicitly marked as signed.

> Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/)

## Responsibilities

| Role | Member | Responsibility |
| --- | --- | --- |
| Author and committer | [@kygwow](https://github.com/kygwow) | Maintains the source, dependencies and build workflow. |
| Reviewer | [@kygwow](https://github.com/kygwow) | Reviews every outside contribution before merge, including scripts and workflow changes. |
| Signing approver | [@kygwow](https://github.com/kygwow) | Checks the commit, test results and build origin before manually approving each signing request. |

The sole maintainer currently holds all three roles. Team members must use multi-factor authentication for GitHub and SignPath. The maintainer investigates reports of misuse and cooperates with the Foundation.

## Windows release process

1. Build from the public repository on GitHub Actions using the [packaging workflow](.github/workflows/package.yml) on `main`. Review the exact commit and require passing tests.
2. Limit signing to `IVAView/IVAView.exe` in the Windows ZIP. Require product name `IVA View` and the product version from the viewer's Cargo manifest. Enforce these restrictions in SignPath before enabling signing. Exclude all DLLs, including upstream codecs, and all other files.
3. Require a manual decision for each request. Verify the returned Authenticode signature and publisher before publishing. Generate checksums and provenance for the final downloadable files.
4. State the signing status and link this policy on each [release page](https://github.com/kygwow/IVAView/releases). Verify downloads using the instructions for that release.

See the [privacy policy](PRIVACY.md) for local storage, network access and third-party services.
