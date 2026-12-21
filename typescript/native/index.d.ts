export {
  maskPhone,
  maskEmail,
  maskAddress,
  conversationRelayTwiml,
  mediaStreamsTwiml,
  resolveOutboundFrom,
  isUnconfiguredDialedNumber,
  buildMemoryPrompt,
  composeMemoryPrompt,
  profilePrompt,
  memoryPrompts,
  webhookUrl,
  websocketUrlAndParams,
  rawWebsocketUrl,
  websocketHost,
} from './binding.cjs';
export type { RequestParts, WebsocketSignedUrl } from './binding.cjs';

/** The loaded addon itself, for the test that checks every function is re-exported. */
export declare const _addon: Record<string, unknown>;
