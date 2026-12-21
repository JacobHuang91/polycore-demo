import { memoryPrompts } from '#native';
import { coreJsonReplacer } from './conversation-session-helpers';
import { Communication } from '../types/conversation';
import { MemoryRetrievalResponse, ObservationInfo, SummaryInfo } from '../types/memory';
import { TACCommunication, TACCommunicationSchema } from '../types/tac';

/**
 * Type guard to check if data is MemoryRetrievalResponse.
 */
function isMemoryRetrievalResponse(
  data: MemoryRetrievalResponse | Communication[]
): data is MemoryRetrievalResponse {
  return !Array.isArray(data);
}

/**
 * Unified response wrapper for TAC.retrieveMemory().
 *
 * Provides a consistent interface for accessing memory data regardless of whether
 * Memory API is configured or falling back to Conversation Orchestrator Communications API.
 *
 * Memory configured:
 * - observations, summaries, communications all populated
 * - communications include Memory-specific fields (author id, name, type, profileId)
 *
 * Conversation Orchestrator fallback:
 * - observations and summaries are empty arrays
 * - communications include Conversation Orchestrator-specific fields (conversationId, accountId, etc.)
 */
export class TACMemoryResponse {
  private readonly _data: MemoryRetrievalResponse | Communication[];
  private readonly _communications: TACCommunication[];

  /**
   * Initialize wrapper with either Memory or Conversation Orchestrator data.
   *
   * @param data - Either MemoryRetrievalResponse (Memory) or Communication[] (Conversation Orchestrator)
   */
  constructor(data: MemoryRetrievalResponse | Communication[]) {
    this._data = data;

    if (isMemoryRetrievalResponse(data)) {
      this._communications = (data.communications ?? []).map(comm =>
        TACCommunicationSchema.parse(comm)
      );
    } else {
      this._communications = data.map(comm => TACCommunicationSchema.parse(comm));
    }
  }

  /**
   * Get observation memories.
   *
   * @returns List of observations if Memory is configured, empty array for Conversation Orchestrator fallback
   */
  get observations(): ObservationInfo[] {
    if (isMemoryRetrievalResponse(this._data)) {
      return this._data.observations;
    }
    return [];
  }

  /**
   * Get summary memories.
   *
   * @returns List of summaries if Memory is configured, empty array for Conversation Orchestrator fallback
   */
  get summaries(): SummaryInfo[] {
    if (isMemoryRetrievalResponse(this._data)) {
      return this._data.summaries;
    }
    return [];
  }

  /**
   * Get communications in unified format with all available fields.
   *
   * Communications are converted to a common format during initialization that includes
   * all fields from both Memory and Conversation Orchestrator APIs. Fields not available from a particular
   * API will be undefined.
   *
   * @returns List of unified communications with all available fields
   */
  get communications(): TACCommunication[] {
    return this._communications;
  }

  /**
   * Check if Memory API is configured and providing full features.
   *
   * @returns true if Memory is configured (observations/summaries available),
   *          false if using Conversation Orchestrator fallback (only communications available)
   */
  get hasMemoryFeatures(): boolean {
    return isMemoryRetrievalResponse(this._data);
  }

  /**
   * Access raw underlying data for advanced use cases.
   *
   * Use this when you need access to all fields from the original API responses,
   * not just the unified common fields.
   *
   * @returns Either MemoryRetrievalResponse or Communication[] depending on configuration
   */
  get rawData(): MemoryRetrievalResponse | Communication[] {
    return this._data;
  }

  /**
   * Build formatted prompt sections from available memory data.
   *
   * Generates markdown-formatted sections for observations, summaries, and communications
   * that can be injected into LLM prompts. Each section includes a heading and formatted content.
   * Sections with no data are omitted from the result.
   *
   * @returns Array of formatted prompt sections, empty array if no memory data available
   */
  buildMemoryPrompts(): string[] {
    // Written by the Rust core (tac_core::adapters::prompt_builder), the same
    // code the Python SDK runs.
    return memoryPrompts(JSON.stringify({ memory: this.promptMemory() }, coreJsonReplacer));
  }

  /**
   * The memory as the core's prompt builder reads it.
   *
   * @internal
   */
  promptMemory(): Record<string, unknown> {
    return {
      observations: this.observations.map(obs => obs.content),
      summaries: this.summaries.map(summary => summary.content),
      communications: this.communications.map(comm => ({
        author_type: comm.author?.type ?? null,
        text: comm.content?.text ?? null,
      })),
    };
  }
}
