"""
Memory prompt builder for TAC adapters.

This module provides a clean class-based API for building LLM prompts from TAC memory
data (observations, summaries, communications) and customer profile information.

All adapters (OpenAI, Anthropic, Bedrock, LangChain, etc.) should use MemoryPromptBuilder
to ensure consistent memory presentation across different LLM providers.
"""

import json
from typing import Any

from tac import _tac_core as _core  # Rust core, compiled into this package
from tac.adapters.options import AdapterOptions
from tac.models.session import ConversationSession
from tac.models.tac import TACMemoryResponse


class MemoryPromptBuilder:
    """
    Builds LLM prompts from TAC memory and profile data.

    This class orchestrates prompt building by calling helper methods on
    TACMemoryResponse and ConversationSession models, then assembles the
    sections into a complete prompt.

    Example:
        >>> prompt = MemoryPromptBuilder.build(memory_response, context, options)
        >>> if prompt:
        ...     # Inject into your LLM messages
        ...     messages.insert(0, {"role": "system", "content": prompt})
    """

    @staticmethod
    def build(
        memory_response: TACMemoryResponse | None = None,
        context: ConversationSession | None = None,
        options: AdapterOptions | None = None,
    ) -> str | None:
        """
        Build a complete memory prompt from TAC data.

        This is the main entry point. Delegates formatting to model helper methods,
        then assembles sections into a complete prompt.

        Args:
            memory_response: Memory data from TAC.retrieve_memory()
            context: Conversation session with profile data
            options: Adapter options for trait filtering

        Returns:
            Formatted prompt string ready for LLM injection, or None if
            no memory/profile data is available.

        Example:
            >>> prompt = MemoryPromptBuilder.build(
            ...     memory_response=memory_response,
            ...     context=context,
            ...     options=AdapterOptions(profile_traits=["Contact"]),
            ... )
            >>> print(prompt)
            # Customer Context
            You have access to the following information about this customer
            from previous interactions:

            ## Customer Profile
            Information about this customer:
            - Contact: {"name": "John Doe", "email": "john@example.com"}

            ## Key Observations
            Important notes about the customer from previous interactions:
            - Customer prefers email communication
        """
        # Early return if no data to format
        if not memory_response and not (context and context.profile):
            return None
        # Written by the core (tac_core::adapters::prompt_builder).
        prompt: str | None = _core.build_memory_prompt(
            _prompt_input(memory_response, context, options)
        )
        return prompt

    @staticmethod
    def compose(
        system_prompt: str | None = None,
        memory_response: TACMemoryResponse | None = None,
        context: ConversationSession | None = None,
        options: AdapterOptions | None = None,
    ) -> str:
        """
        Compose system prompt with memory context.

        Appends memory to system_prompt if available. Always returns a string.

        Example:
            >>> prompt = MemoryPromptBuilder.compose(
            ...     "You are a helpful assistant", memory_response, context
            ... )
        """
        # Written by the core (tac_core::adapters::prompt_builder).
        prompt: str = _core.compose_memory_prompt(
            system_prompt, _prompt_input(memory_response, context, options)
        )
        return prompt


def _prompt_input(
    memory_response: TACMemoryResponse | None,
    context: ConversationSession | None,
    options: AdapterOptions | None,
) -> str:
    """The prompt builder's input as the core reads it (JSON)."""
    data: dict[str, Any] = {
        "trait_groups": options.get_profile_traits() if options else None,
    }
    if context and context.profile and context.profile.traits:
        data["profile_traits"] = context.profile.traits
    if memory_response:
        data["memory"] = memory_response._prompt_memory()
    return json.dumps(data, default=str)
