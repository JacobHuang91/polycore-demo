// Runs every conformance feature against the TypeScript SDK, through its
// public API. Features use Python's names; this harness converts them.
import { readFileSync, readdirSync, statSync } from "node:fs";
import net from "node:net";
import path from "node:path";
import { isDeepStrictEqual } from "node:util";
import { fileURLToPath } from "node:url";
import twilio from "twilio";
import * as sdk from "twilio-agent-connect";

const FEATURES = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  "../features",
);
type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
type Feature = {
  config?: Record<string, Json>;
  channel?: Record<string, Json>;
  steps: Record<string, Json>[];
  expect: { results: Json[] };
};
const api = sdk as unknown as Record<string, any>;

function featureFiles(dir: string): string[] {
  return readdirSync(dir)
    .flatMap((name) => {
      const full = path.join(dir, name);
      return statSync(full).isDirectory()
        ? featureFiles(full)
        : full.endsWith(".json")
          ? [full]
          : [];
    })
    .sort();
}

// `from_` → `from`, `welcome_greeting` → `welcomeGreeting`.
const camel = (name: string): string =>
  name
    .replace(/_$/, "")
    .replace(/_([a-z0-9])/g, (_, c: string) => c.toUpperCase());
// Values under these keys are the caller's own data, not SDK names.
const VERBATIM = new Set([
  "traits",
  "extra",
  "custom_parameters",
  "default_session_config",
]);
function camelKeys(value: Json): any {
  if (Array.isArray(value)) return value.map(camelKeys);
  if (value === null || typeof value !== "object") return value;
  return Object.fromEntries(
    Object.entries(value).map(([k, v]) => [
      camel(k),
      VERBATIM.has(k) ? v : camelKeys(v),
    ]),
  );
}

// `adapters.MemoryPromptBuilder.compose` → `MemoryPromptBuilder.compose`; the
// Python module path is dropped, a function name is camelCased.
function resolve(name: string): { target: any; owner: any } {
  const parts = name.split(".");
  const first = parts.findIndex((p) => /^[A-Z]/.test(p));
  const names =
    first === -1 ? [camel(parts[parts.length - 1]!)] : parts.slice(first);
  let owner: any = api;
  let target: any = api;
  for (const part of names) {
    owner = target;
    target = target?.[part];
  }
  if (target === undefined) throw new Error(`not exported: ${names.join(".")}`);
  return { target, owner };
}

// `{"$new": type, "args": [...]}` constructs an SDK type: a class is
// instantiated, a type with a zod schema is parsed, any other is a plain object.
function build(value: Json): any {
  if (Array.isArray(value)) return value.map(build);
  if (value === null || typeof value !== "object") return value;
  if (typeof value.$new === "string") {
    const typeName = value.$new.split(".").pop()!;
    const args = ((value.args as Json[]) ?? []).map((a) =>
      a !== null && typeof a === "object" && !("$new" in a)
        ? camelKeys(a)
        : build(a),
    );
    const ctor = api[typeName];
    if (typeof ctor === "function")
      return new ctor(...args.map((a) => (a?.$new ? build(a) : a)));
    const schema = api[`${typeName}Schema`];
    return schema ? schema.parse(withDates(schema, args[0])) : args[0];
  }
  return Object.fromEntries(
    Object.entries(value).map(([k, v]) => [k, build(v)]),
  );
}

// JSON has no dates: a top-level field the schema types as a Date is given as
// an ISO-8601 string, which Python's models parse themselves.
function withDates(schema: any, value: any): any {
  const shape = schema?.shape ?? {};
  return Object.fromEntries(
    Object.entries(value ?? {}).map(([k, v]) => [
      k,
      shape[k]?.def?.type === "date" && typeof v === "string" ? new Date(v) : v,
    ]),
  );
}

async function makeVoiceChannel(feature: Feature): Promise<any> {
  const tac = await api.TAC.create({
    config: new api.TACConfig(camelKeys(feature.config ?? {})),
  });
  const { provider = "conversation_relay", ...options } = (feature.channel ??
    {}) as Record<string, Json>;
  if (provider === "openai_realtime") {
    return new api.VoiceChannel(
      tac,
      new api.OpenAIRealtimeProviderConfig(camelKeys(options)),
    );
  }
  return new api.VoiceChannel(tac);
}

const twimlRequest = (webhook: Record<string, string>): any =>
  api.TwiMLRequestSchema.parse(
    Object.fromEntries(
      Object.entries(webhook).map(([k, v]) => [
        k[0]!.toLowerCase() + k.slice(1),
        v,
      ]),
    ),
  );

async function signedRequest(
  feature: Feature,
  step: Record<string, any>,
): Promise<number> {
  const voice = await makeVoiceChannel(feature);
  const server = new api.TACServer(voice.tac, {
    voiceChannel: voice,
    port: 0,
    host: "127.0.0.1",
  });
  const form: Record<string, string> = step.form ?? {};
  const authToken = feature.config!.auth_token as string;
  try {
    await server.start();
    const response = await server.fastify.inject({
      method: "POST",
      url: step.path,
      headers: {
        "content-type": "application/x-www-form-urlencoded",
        ...step.headers,
        "x-twilio-signature": twilio.getExpectedTwilioSignature(
          authToken,
          step.signed_url,
          form,
        ),
      },
      payload: new URLSearchParams(form).toString(),
    });
    return response.statusCode;
  } finally {
    await server.stop();
  }
}

async function runStep(
  feature: Feature,
  step: Record<string, any>,
): Promise<Json> {
  if ("call" in step) {
    const { target, owner } = resolve(step.call);
    return (await target.apply(owner, build(step.args ?? []))) ?? null;
  }
  if ("incoming_call" in step) {
    const voice = await makeVoiceChannel(feature);
    const options = step.twiml_options
      ? { hostTwimlOptions: camelKeys(step.twiml_options) }
      : undefined;
    return voice.handleIncomingCall(twimlRequest(step.incoming_call), options);
  }
  if ("outbound_call" in step) {
    const voice = await makeVoiceChannel(feature);
    return voice.initiateOutboundConversation(camelKeys(step.outbound_call));
  }
  if ("signed_request" in step)
    return signedRequest(feature, step.signed_request);
  throw new Error(`unknown step: ${JSON.stringify(step)}`);
}

beforeAll(() => {
  // No network: every TCP connection is refused.
  net.Socket.prototype.connect = function () {
    throw new Error("network blocked: the SDK sent a request");
  } as never;
  for (const name of Object.keys(process.env)) {
    if (/^(TWILIO_|CONVERSATION_INTELLIGENCE_|OPENAI_)/.test(name))
      delete process.env[name];
  }
  process.env.TAC_ANALYTICS_DISABLED = "true";
});

describe.each(
  featureFiles(FEATURES).map((f) => [path.relative(FEATURES, f), f]),
)("%s", (_, file) => {
  const feature: Feature = JSON.parse(readFileSync(file, "utf-8"));
  feature.steps.forEach((step, i) => {
    it(`step ${i} ${JSON.stringify(step).slice(0, 100)}`, async () => {
      let actual: Json;
      try {
        actual = await runStep(feature, step);
      } catch (error) {
        actual = { error: (error as Error).message };
      }
      const expected = feature.expect.results[i];
      if (!isDeepStrictEqual(actual, expected)) {
        throw new Error(
          `expected: ${JSON.stringify(expected)}\n  actual:   ${JSON.stringify(actual)}`,
        );
      }
    });
  });
});
