<div align="center">
  <img src="python/logo.svg" alt="TAC Logo" width="120" height="120">
  <h1>Twilio Agent Connect</h1>
  <p>SDKs for building context-aware AI agents on Twilio: Conversation Memory, Conversation Orchestrator, ConversationRelay and Media Streams.</p>
  <p>
    <a href="https://www.twilio.com/docs/conversations/agent-connect">Documentation</a>
    ◆ <a href="https://www.twilio.com/docs/conversations/agent-connect/quickstart">Quickstart</a>
  </p>
</div>

This repository holds every Twilio Agent Connect (TAC) package. Each one lives in its own folder, is versioned and released on its own, and keeps its own README, changelog in GitHub releases, and development commands.

| Package | Folder | Install | API reference |
|---|---|---|---|
| Python SDK | [`python/`](python/) | `pip install twilio-agent-connect` | [Python](https://twilio.github.io/twilio-agent-connect/python/) |
| TypeScript SDK | [`typescript/`](typescript/) | `npm install twilio-agent-connect` | [TypeScript](https://twilio.github.io/twilio-agent-connect/typescript/) |
| AWS | [`partners/aws/`](partners/aws/) | `pip install twilio-agent-connect-aws` | [AWS](https://twilio.github.io/twilio-agent-connect/aws/) |
| Microsoft | [`partners/microsoft/`](partners/microsoft/) | `pip install twilio-agent-connect-microsoft` | [Microsoft](https://twilio.github.io/twilio-agent-connect/microsoft/) |
| Google | [`partners/google/`](partners/google/) | `pip install twilio-agent-connect-google` | [Google](https://twilio.github.io/twilio-agent-connect/google/) |

The partner packages depend on the Python SDK from PyPI.

## Releases

Each package is released from a tag named after it, for example `twilio-agent-connect-python@2.8.0` or `twilio-agent-connect-typescript@2.8.0`. Filter the [releases](../../releases) by package name to see one package's history.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). To report a vulnerability, see [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE)
