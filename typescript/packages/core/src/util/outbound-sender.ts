import { resolveOutboundFrom } from '#native';

/**
 * Outbound sender resolution shared by messaging channels and voice providers.
 */

/**
 * Resolve the outbound sender address for a channel.
 *
 * `requested` (the caller's `options.from`) wins when it is one of the
 * channel's configured senders; otherwise throws. When omitted, the channel
 * default is used.
 *
 * @param requested - The caller's `options.from`, if any
 * @param options.allowlist - The channel's configured senders
 * @param options.default - The channel's default sender
 * @param options.channel - Channel label used in error messages (e.g. `sms`)
 */
export function resolveOutboundSender(
  requested: string | undefined,
  options: { allowlist: string[]; default: string | undefined; channel: string }
): string {
  // The Rust core decides and writes the error text
  // (tac_core::channels::base), the same code the Python SDK runs.
  return resolveOutboundFrom(requested, options.allowlist, options.default, options.channel);
}
