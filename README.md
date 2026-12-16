# twilio-agent-connect monorepo migration

`migrate.sh` builds the `twilio-agent-connect` monorepo from the five public repos
(`twilio-agent-connect-{python,typescript,aws,microsoft,google}`), keeping every
commit, author and tag, then checks the result against the originals.

```bash
./migrate.sh /tmp/tac-mono https://github.com/JacobHuang91/polycore-demo.git
```

- Layout: `python/`, `typescript/`, `partners/{aws,microsoft,google}/`
- Tags: `v1.2.3` in `twilio-agent-connect-<r>` becomes `twilio-agent-connect-<r>@1.2.3`
- The optional second argument cherry-picks the root CI commits from that repo's
  `tac-monorepo` branch.
- Needs only git. Pushes nothing. Takes about a minute.

Run it again on freeze day so the monorepo has the latest commits, then push
`main` and the tags to `twilio/twilio-agent-connect`.
