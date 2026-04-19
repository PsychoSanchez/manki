<script lang="ts">
  import { getHistory, lookupWord } from "../lib/tauri";
  import type { DictionaryEntry, Word } from "../lib/types";

  let words = $state<Word[]>([]);
  let errorMsg = $state<string | null>(null);
  let loaded = $state(false);

  let selected = $state<Word | null>(null);
  let detail = $state<DictionaryEntry | null>(null);
  let detailLoading = $state(false);
  let detailError = $state<string | null>(null);

  export async function load() {
    errorMsg = null;
    try {
      words = await getHistory();
      loaded = true;
    } catch (err) {
      errorMsg = String(err);
      loaded = true;
    }
  }

  async function openWord(word: Word) {
    selected = word;
    detail = null;
    detailError = null;
    detailLoading = true;
    try {
      detail = await lookupWord(word.original);
    } catch (err) {
      detailError = String(err);
    } finally {
      detailLoading = false;
    }
  }

  function close() {
    selected = null;
    detail = null;
    detailError = null;
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") close();
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="h-full overflow-y-auto">
  {#if !loaded}
    <p class="mt-12 text-center font-['DM_Mono'] text-[0.88rem] text-[#7a6e5e]">Loading…</p>
  {:else if errorMsg}
    <p class="mt-12 text-center font-['DM_Mono'] text-[0.88rem] text-[#b5524f]">Error: {errorMsg}</p>
  {:else if words.length === 0}
    <p class="mt-12 text-center font-['DM_Mono'] text-[0.88rem] text-[#7a6e5e]">No words yet. Search for something.</p>
  {:else}
    <ul class="list-none">
      {#each words as word (word.id)}
        <li class="border-b border-[#2a2720]">
          <button
          onclick={() => openWord(word)}
          class="flex w-full cursor-pointer items-baseline justify-between gap-4 py-3 text-left transition-colors hover:bg-[#1e1c17]"
        >
          <span class="shrink-0 font-['Cormorant_Garamond'] text-[1.25rem] font-semibold text-[#e4dece]">
            {word.original}
          </span>
          <span class="max-w-[60%] overflow-hidden text-ellipsis whitespace-nowrap font-['DM_Mono'] text-[0.82rem] text-[#a89880]">
            {word.translation}
          </span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

{#if selected}
  <!-- Backdrop -->
  <div
    role="button"
    tabindex="-1"
    class="fixed inset-0 z-10 bg-[#0d0c0a]/70"
    onclick={close}
    onkeydown={() => {}}
    aria-label="Close"
  ></div>

  <!-- Detail panel -->
  <div class="fixed inset-x-0 bottom-0 z-20 max-h-[80%] overflow-y-auto rounded-t-2xl border-t border-[#2a2720] bg-[#13120f] p-5 shadow-2xl">
    <!-- Header -->
    <div class="mb-4 flex items-start justify-between gap-3">
      <div>
        <h2 class="font-['Cormorant_Garamond'] text-[2rem] font-semibold leading-none text-[#e4dece]">
          {selected.original}
        </h2>
        {#if detail?.part_of_speech}
          <div class="mt-1 font-['DM_Mono'] text-[0.72rem] tracking-[0.12em] uppercase text-[color:var(--color-accent)]">
            {detail.part_of_speech}
          </div>
        {/if}
      </div>
      <button
        onclick={close}
        class="mt-1 shrink-0 font-['DM_Mono'] text-[0.8rem] text-[#5a5040] hover:text-[#a89880]"
      >esc</button>
    </div>

    {#if detailLoading}
      <p class="font-['DM_Mono'] text-[0.88rem] text-[#7a6e5e]">Looking up…</p>
    {:else if detailError}
      <p class="font-['DM_Mono'] text-[0.88rem] text-[#b5524f]">{detailError}</p>
    {:else if detail}
      {#if detail.translation}
        <p class="mb-3 font-['Cormorant_Garamond'] text-[1.4rem] font-semibold leading-snug text-[color:var(--color-accent)]">
          {detail.translation}
        </p>
      {/if}
      {#if detail.definition}
        <p class="mb-4 border-t border-[#2a2720] pt-3 text-[0.95rem] leading-[1.7] text-[#e4dece]">
          {detail.definition}
        </p>
      {/if}
      {#if detail.synonyms.length || detail.typical_connections.length}
        <div class="space-y-1.5 border-t border-[#2a2720] pt-3">
          {#if detail.synonyms.length}
            <div class="font-['DM_Mono'] text-[0.82rem] text-[#9a9080]">
              <span class="text-[#c8a84b]">syn</span>
              {" — "}{detail.synonyms.join(", ")}
            </div>
          {/if}
          {#if detail.typical_connections.length}
            <div class="font-['DM_Mono'] text-[0.82rem] text-[#9a9080]">
              <span class="text-[#c8a84b]">col</span>
              {" — "}{detail.typical_connections.join(", ")}
            </div>
          {/if}
        </div>
      {/if}
      <details class="mt-4 border-t border-[#2a2720] pt-3">
        <summary class="cursor-pointer select-none font-['DM_Mono'] text-[0.75rem] tracking-[0.08em] uppercase text-[#5a5040] hover:text-[#7a6e5e]">
          raw text
        </summary>
        <pre class="mt-2 overflow-wrap-break-word whitespace-pre-wrap font-['DM_Mono'] text-[0.78rem] text-[#6b6354]">{detail.raw}</pre>
      </details>
    {/if}
  </div>
{/if}
