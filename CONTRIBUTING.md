# Contributing to Twilio Agent Connect

Thanks for helping improve Twilio Agent Connect. This repository holds several packages, and each one has its own development setup and coding rules:

| Package | Guide |
|---|---|
| Python SDK | [python/CONTRIBUTING.md](python/CONTRIBUTING.md) |
| TypeScript SDK | [typescript/CONTRIBUTING.md](typescript/CONTRIBUTING.md) |
| AWS | [partners/aws/CONTRIBUTING.md](partners/aws/CONTRIBUTING.md) |
| Microsoft | [partners/microsoft/CONTRIBUTING.md](partners/microsoft/CONTRIBUTING.md) |
| Google | [partners/google/CONTRIBUTING.md](partners/google/CONTRIBUTING.md) |

## Across packages

- Questions about using the SDKs go to [Twilio Support](https://www.twilio.com/help/contact). GitHub issues are for bugs and feature requests.
- Open one pull request per change, even when it touches several packages. CI runs only the checks for the folders you changed, and the `gate` check must pass.
- A behavior change in one SDK should land in the other SDK in the same pull request, or say in the description why it doesn't apply.
- Don't bump versions in a feature pull request: releases bump one package at a time.
- Security issues: don't open a public issue. See [SECURITY.md](SECURITY.md).

By contributing you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
