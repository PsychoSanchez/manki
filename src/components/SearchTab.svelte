<script lang="ts">
  import { lookupWord, saveWord } from "../lib/tauri";
  import type { DictionaryEntry } from "../lib/types";

  let query = $state("");
  let status = $state("");
  let saved = $state(false);
  let entry = $state<DictionaryEntry | null>(null);
  let errorMsg = $state<string | null>(null);

  let currentWord = "";
  let pendingSave: { word: string; translation: string } | null = null;
  let saveTimer: ReturnType<typeof setTimeout> | null = null;

  function debounce<T extends (...args: never[]) => void>(fn: T, ms: number): T {
    let timer: ReturnType<typeof setTimeout>;
    return ((...args: Parameters<T>) => {
      clearTimeout(timer);
      timer = setTimeout(() => fn(...args), ms);
    }) as T;
  }

  function scheduleSave(word: string, translation: string) {
    pendingSave = { word, translation };
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(flushSave, 3000);
  }

  async function flushSave() {
    if (!pendingSave) return;
    const { word, translation } = pendingSave;
    pendingSave = null;
    try {
      await saveWord(word, translation);
      if (currentWord === word) saved = true;
    } catch (err) {
      console.error("save_word error:", err);
      const msg = String(err);
      if (currentWord === word && msg.includes("blocked")) {
        status = "This word is blocked and won't be saved to history.";
      }
    }
  }

  function onBlur() {
    if (saveTimer) clearTimeout(saveTimer);
    flushSave();
  }

  const handleSearch = debounce(async (raw: string) => {
    const word = raw.trim();
    if (!word) {
      entry = null;
      errorMsg = null;
      saved = false;
      status = "";
      return;
    }

    currentWord = word;
    status = "looking up…";
    saved = false;
    entry = null;
    errorMsg = null;

    try {
      const result = await lookupWord(word);
      if (currentWord !== word) return;
      entry = result;
      status = "";
      const translation = (result.translation ?? result.definition ?? result.raw).slice(0, 300);
      scheduleSave(word, translation);
    } catch (err) {
      if (currentWord !== word) return;
      errorMsg = String(err);
      status = "";
    }
  }, 350);

  $effect(() => {
    handleSearch(query);
  });
</script>

<div class="flex h-full flex-col">
  <!-- Search input — editorial bottom-border style -->
  <div class="border-b border-[#2a2720] pb-2">
    <input
      type="text"
      placeholder="enter a word…"
      autocomplete="off"
      spellcheck={false}
      bind:value={query}
      onblur={onBlur}
      class="w-full bg-transparent font-['Cormorant_Garamond'] text-[1.6rem] font-semibold text-[#e4dece] placeholder-[#2e2b25] outline-none"
    />
  </div>

  <!-- Status / feedback line -->
  <div class="mt-2 min-h-[1.2em] font-['DM_Mono'] text-[0.8rem] tracking-[0.02em] text-[#7a6e5e]">
    {status}
  </div>

  {#if saved}
    <div class="font-['DM_Mono'] text-[0.8rem] text-[#6a9e58]">✓ saved</div>
  {/if}

  {#if errorMsg}
    <div class="mt-1 font-['DM_Mono'] text-[0.85rem] text-[#b5524f]">{errorMsg}</div>
  {/if}

  {#if entry}
    <div class="mt-3 overflow-y-auto">
      {#if entry.part_of_speech}
        <div class="mb-2 font-['DM_Mono'] text-[0.72rem] tracking-[0.12em] uppercase text-[color:var(--color-accent)]">
          {entry.part_of_speech}
        </div>
      {/if}
      {#if entry.translation}
        <p class="mb-3 font-['Cormorant_Garamond'] text-[1.4rem] font-semibold leading-snug text-[color:var(--color-accent)]">
          {entry.translation}
        </p>
      {/if}
      {#if entry.definition}
        <p class="mb-4 border-t border-[#2a2720] pt-3 text-[0.95rem] leading-[1.7] text-[#e4dece]">
          {entry.definition}
        </p>
      {/if}
      {#if entry.synonyms.length || entry.typical_connections.length}
        <div class="space-y-1.5 border-t border-[#2a2720] pt-3">
          {#if entry.synonyms.length}
            <div class="font-['DM_Mono'] text-[0.82rem] text-[#9a9080]">
              <span class="text-[#c8a84b]">syn</span>
              {" — "}{entry.synonyms.join(", ")}
            </div>
          {/if}
          {#if entry.typical_connections.length}
            <div class="font-['DM_Mono'] text-[0.82rem] text-[#9a9080]">
              <span class="text-[#c8a84b]">col</span>
              {" — "}{entry.typical_connections.join(", ")}
            </div>
          {/if}
        </div>
      {/if}
      <details class="mt-4 border-t border-[#2a2720] pt-3">
        <summary class="cursor-pointer select-none font-['DM_Mono'] text-[0.75rem] tracking-[0.08em] uppercase text-[#5a5040] hover:text-[#7a6e5e]">
          raw text
        </summary>
        <pre class="mt-2 overflow-wrap-break-word whitespace-pre-wrap font-['DM_Mono'] text-[0.78rem] text-[#6b6354]">{entry.raw}</pre>
      </details>
    </div>
  {/if}
</div>
