import { conversationRelayTwiml } from '#native';
import type { VoiceTwiMLOptionsConversationRelay } from '../../../types/index';
import type { ConversationRelayProviderConfigOptions } from './config';
import { studioVoiceHandoffUrl } from '../../../util/handoff-urls';
import { TwiMLBuilderBase, coreTwimlOptionsJson } from '../twiml';

/** Fixed default welcome greeting applied when no layer sets one. */
const DEFAULT_WELCOME_GREETING = 'Hello! How can I assist you today?';

/** Fields excluded from the option overlays; resolved separately. */
const SKIP_ACTION_URL = ['actionUrl'] as const;

/** Per-call inputs to {@link TwiMLBuilderConversationRelay.build}. */
export interface BuildTwiMLInputs {
  /**
   * Per-call overrides from the host owning the route (e.g. a per-call
   * `websocketUrl` with an affinity token). Lowest of the option layers.
   */
  host?: VoiceTwiMLOptionsConversationRelay | undefined;
  /**
   * Per-call overrides — the `onInboundCallTwiml` customizer's output for
   * inbound, or `InitiateVoiceConversationOptions.twimlOptions` for outbound.
   * Highest layer.
   */
  perCall?: VoiceTwiMLOptionsConversationRelay | undefined;
  /**
   * Dedicated per-call WebSocket override that wins over any `websocketUrl`
   * coming through the option layers. Used by outbound, which takes it as its
   * own argument.
   */
  websocketUrl?: string | undefined;
}

/**
 * Builds the TwiML for a ConversationRelay call, owning every layering and
 * resolution decision so `VoiceChannel` doesn't have to.
 */
export class TwiMLBuilderConversationRelay extends TwiMLBuilderBase<ConversationRelayProviderConfigOptions> {
  /**
   * Field names on {@link VoiceTwiMLOptionsConversationRelay} that map directly to `<ConversationRelay>`
   * attributes (camelCase, emitted as-is). Excludes the fields handled specially
   * by {@link generateTwiml}: websocketUrl (resolved through the layered merge and
   * emitted as the `url` attribute), actionUrl, languages, customParameters, extra.
   */
  protected static readonly RELAY_ATTR_FIELDS: readonly (keyof VoiceTwiMLOptionsConversationRelay)[] =
    [
      'welcomeGreeting',
      'welcomeGreetingInterruptible',
      'conversationConfiguration',
      'conversationId',
      'language',
      'ttsLanguage',
      'transcriptionLanguage',
      'voice',
      'ttsProvider',
      'transcriptionProvider',
      'speechModel',
      'elevenlabsTextNormalization',
      'eotThreshold',
      'partialPrompts',
      'deepgramSmartFormat',
      'speechTimeout',
      'interruptible',
      'interruptSensitivity',
      'reportInputDuringAgentSpeech',
      'ignoreBackchannel',
      'preemptible',
      'dtmfDetection',
      'hints',
      'events',
      'debug',
      'intelligenceService',
    ];

  /**
   * Build the TwiML XML for one call.
   *
   * @param caller - Name of the calling method, used in the "no WebSocket URL"
   *   error so it points at the API the developer actually called.
   * @param options - Per-call option layers and WebSocket override.
   * @throws {Error} if no layer and no `TACConfig`-derived default supplies a
   *   WebSocket URL.
   */
  public build(caller: string, options?: BuildTwiMLInputs): string {
    return this.buildResolved(
      caller,
      this.resolveOptions(options?.host, options?.perCall),
      options?.websocketUrl
    );
  }

  /**
   * Build the TwiML XML from options already merged by {@link resolveOptions}.
   *
   * `conversationConfiguration` is dropped whenever a `conversationId` is set:
   * ConversationRelay applies the configuration's grouping rules and ignores
   * `conversationId` when both are present. An empty `conversationId` counts
   * as unset and is not emitted.
   *
   * @param websocketUrl - Dedicated per-call override; see
   *   {@link BuildTwiMLInputs.websocketUrl}.
   */
  public buildResolved(
    caller: string,
    merged: VoiceTwiMLOptionsConversationRelay,
    websocketUrl?: string
  ): string {
    const resolvedWebsocketUrl = websocketUrl ?? merged.websocketUrl ?? this.defaultWebsocketUrl();
    if (!resolvedWebsocketUrl) {
      throw this.missingWebsocketUrlError(caller);
    }

    return this.generateTwiml(resolvedWebsocketUrl, merged);
  }

  /**
   * Layer TwiML options, lowest precedence first: TAC defaults → `host`
   * (calling host's per-call values) → channel `defaultTwimlOptions` → `perCall`
   * (application customizer output for inbound, or
   * `InitiateVoiceConversationOptions.twimlOptions` for outbound).
   *
   * `actionUrl` is skipped by the overlays on purpose — it's resolved once via
   * {@link resolveActionUrl} looking at every layer at once, and that resolved
   * value is written into `merged` before the overlays run. Letting it through
   * would let a higher-priority layer that didn't set actionUrl silently clobber
   * a lower layer that did.
   */
  public resolveOptions(
    host: VoiceTwiMLOptionsConversationRelay | undefined,
    perCall: VoiceTwiMLOptionsConversationRelay | undefined
  ): VoiceTwiMLOptionsConversationRelay {
    const merged: VoiceTwiMLOptionsConversationRelay = {
      welcomeGreeting: DEFAULT_WELCOME_GREETING,
      ...(this.tacConfig.isOrchestratorEnabled() &&
      this.tacConfig.conversationConfigurationId !== undefined
        ? { conversationConfiguration: this.tacConfig.conversationConfigurationId }
        : {}),
    };
    const resolvedActionUrl = this.resolveActionUrl(host, perCall);
    if (resolvedActionUrl !== undefined) {
      merged.actionUrl = resolvedActionUrl;
    }
    if (host) {
      this.overlayFields(merged, host, SKIP_ACTION_URL);
    }
    if (this.channelConfig.defaultTwimlOptions) {
      this.overlayFields(merged, this.channelConfig.defaultTwimlOptions, SKIP_ACTION_URL);
    }
    if (perCall) {
      this.overlayFields(merged, perCall, SKIP_ACTION_URL);
    }
    return merged;
  }

  /**
   * Resolve the TwiML `<Connect action=...>` URL.
   *
   * Precedence (highest to lowest):
   *   1. application customizer
   *   2. channel `defaultTwimlOptions`
   *   3. `host` (calling host's per-call options)
   *   4. Studio handoff (when `studioHandoffFlowSid` is configured)
   *   5. Channel default — derived from `TACConfig.voicePublicDomain` +
   *      `TACConfig.voiceActionPath`.
   *
   * User-expressed intent (Studio handoff is configured explicitly on
   * `TACConfig`) beats the SDK's generated cleanup default.
   *
   * Explicit `actionUrl: undefined` on a layer (key present, value undefined)
   * suppresses `<Connect action=...>` entirely — all lower layers are skipped.
   * `actionUrl` left absent (key not present) falls through to the next layer.
   */
  protected resolveActionUrl(
    host: VoiceTwiMLOptionsConversationRelay | undefined,
    customized: VoiceTwiMLOptionsConversationRelay | undefined
  ): string | undefined {
    if (customized && 'actionUrl' in customized) {
      return customized.actionUrl;
    }
    const defaults = this.channelConfig.defaultTwimlOptions;
    if (defaults && 'actionUrl' in defaults) {
      return defaults.actionUrl;
    }
    if (host && 'actionUrl' in host) {
      return host.actionUrl;
    }
    if (this.tacConfig.studioHandoffFlowSid) {
      return studioVoiceHandoffUrl(this.tacConfig.accountSid, this.tacConfig.studioHandoffFlowSid);
    }
    return this.defaultActionUrl();
  }

  /**
   * Generate TwiML XML for ConversationRelay from a merged {@link VoiceTwiMLOptionsConversationRelay}.
   *
   * This is the low-level emitter used by {@link build} after layering. It
   * mirrors the Python SDK's `generate_twiml`.
   *
   * @param websocketUrl - Public WebSocket URL (e.g. 'wss://example.ngrok.app/ws').
   * @param options - Merged VoiceTwiMLOptionsConversationRelay to emit.
   * @returns TwiML XML string ready to return to Twilio.
   */
  protected generateTwiml(
    websocketUrl: string,
    options: VoiceTwiMLOptionsConversationRelay
  ): string {
    // The XML is written by the Rust core (tac_core::channels::voice::
    // conversation_relay::twiml), the same code the Python SDK runs.
    return conversationRelayTwiml(websocketUrl, coreTwimlOptionsJson(options));
  }
}
