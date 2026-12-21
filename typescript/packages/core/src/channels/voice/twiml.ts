import { tagCallbackUrl, type TACConfig } from '../../lib/config';
import type { Logger } from '../../lib/logger';

/**
 * Filter out undefined values from a configuration object.
 * Keeps null, false, 0, and empty strings as they are valid values.
 */
export function filterUnsetValues(config: Record<string, unknown>): Record<string, unknown> {
  const filtered: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(config)) {
    if (value !== undefined) {
      filtered[key] = value;
    }
  }
  return filtered;
}

/** `welcomeGreeting` → `welcome_greeting`: the core reads Python's option names. */
function snakeCase(name: string): string {
  return name.replace(/[A-Z]/g, c => `_${c.toLowerCase()}`);
}

/**
 * Merged TwiML options as the Rust core reads them: JSON with Python's field
 * names. Typed fields and `<Language>` entries are renamed; `extra` and
 * `customParameters` keep their own keys, as in Python. Unset fields are left
 * out.
 */
export function coreTwimlOptionsJson(options: object): string {
  const out: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(options)) {
    if (value === undefined) {
      continue;
    }
    if (key === 'languages' && Array.isArray(value)) {
      out.languages = value.map((lang: Record<string, unknown>) =>
        Object.fromEntries(
          Object.entries(filterUnsetValues(lang)).map(([k, v]) => [snakeCase(k), v])
        )
      );
    } else {
      out[snakeCase(key)] = value;
    }
  }
  return JSON.stringify(out);
}

/**
 * Common construction and option-layering helpers shared by every provider's
 * TwiML builder.
 *
 * Subclasses take `TACConfig` and their provider's channel config wholesale
 * (not individual derived values) so a later change to either — a new field, a
 * new default — is a change to the builder alone, not a change to what
 * `VoiceChannel` has to compute and hand over.
 *
 * @internal
 */
export abstract class TwiMLBuilderBase<TChannelConfig = unknown> {
  protected readonly tacConfig: TACConfig;
  protected readonly channelConfig: TChannelConfig;
  protected readonly logger: Logger;

  /**
   * Whether the provider's WebSocket URL may carry a query string. Media
   * Streams' `<Stream url>` rejects one, so it opts out of `accountSid` tagging.
   */
  protected readonly websocketUrlTakesQuery: boolean = true;

  constructor(tacConfig: TACConfig, channelConfig: TChannelConfig, logger: Logger) {
    this.tacConfig = tacConfig;
    this.channelConfig = channelConfig;
    this.logger = logger;
  }

  /**
   * Apply fields explicitly present on `source` onto `target`, except those
   * named in `skip`.
   *
   * Nested objects, arrays, and dicts replace wholesale — there's no per-key
   * merging.
   *
   * "Explicitly present" is detected via key presence (`Object.keys`), which
   * mirrors Python's `model_fields_set`: a key set to `undefined` is still
   * "present" and overrides lower layers, while an absent key falls through.
   */
  protected overlayFields(
    target: Record<string, unknown>,
    source: Record<string, unknown>,
    skip: readonly string[] = []
  ): void {
    for (const key of Object.keys(source)) {
      if (skip.includes(key)) {
        continue;
      }
      target[key] = source[key];
    }
  }

  /**
   * The error thrown when no layer and no `TACConfig`-derived default supplies
   * a WebSocket URL. `caller` names the API the developer actually called.
   */
  protected missingWebsocketUrlError(caller: string): Error {
    return new Error(
      `${caller} needs a WebSocket URL. Set TWILIO_VOICE_PUBLIC_DOMAIN ` +
        '(or TACConfig.voicePublicDomain).'
    );
  }

  /**
   * The WebSocket URL derived from `TACConfig.voiceCallbackDomain` +
   * `TACConfig.voiceWebsocketPath`, or undefined when no public domain is set.
   *
   * Uses `voiceCallbackDomain`, so a deployment that sets
   * `instancePublicDomain` pins the call to this process from its very first
   * connection.
   */
  protected defaultWebsocketUrl(): string | undefined {
    const domain = this.tacConfig.voiceCallbackDomain;
    if (!domain) {
      return undefined;
    }
    const url = `wss://${domain}${this.tacConfig.voiceWebsocketPath}`;
    return this.websocketUrlTakesQuery ? tagCallbackUrl(this.tacConfig, url) : url;
  }

  /**
   * Resolve the default `<Connect action=...>` cleanup URL from
   * `TACConfig.voiceCallbackDomain` + `TACConfig.voiceActionPath`.
   *
   * Returns undefined if no public domain is set; that's fine because
   * actionUrl has higher-priority layers (customizer, twimlOptions, Studio
   * handoff) above this fallback.
   */
  protected defaultActionUrl(): string | undefined {
    const domain = this.tacConfig.voiceCallbackDomain;
    if (domain) {
      return tagCallbackUrl(this.tacConfig, `https://${domain}${this.tacConfig.voiceActionPath}`);
    }
    return undefined;
  }
}
