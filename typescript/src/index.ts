// Demo TypeScript SDK. The logic is in the Rust core, loaded from native/ (one addon per platform,
// all shipped in this one package; the napi-rs loader picks the one for this machine).
import * as core from "#native";

/** Version of the Rust core compiled into this package. */
export function coreVersion(): string {
  return core.version();
}

/** Mask a phone number, keeping the first 2 and last 4 characters. */
export function maskPhone(value?: string | null): string {
  return core.maskPhone(value ?? undefined);
}

/** Greet someone. Throws for an empty or blank name. */
export function greet(name: string): string {
  return core.greet(name);
}
