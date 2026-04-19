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
    status = "Looking up…";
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
  <input
    type="text"
    placeholder="Type a word to look up…"
    autocomplete="off"
    spellcheck={false}
    bind:value={query}
    onblur={onBlur}
    class="mb-2 w-full rounded-lg border border-(--color-border) bg-(--color-card-bg) px-3.5 py-2.5 text-[1.15rem] outline-none transition-colors focus:border-(--color-accent)"
  />

  <div class="mb-1 min-h-[1.2em] text-[0.82rem] text-gray-400">{status}</div>

  {#if saved}
    <div class="mb-2 text-[0.82rem] font-medium text-green-500">✓ Saved to history</div>
  {/if}

  {#if errorMsg}
    <div class="rounded-lg border border-(--color-border) bg-(--color-card-bg) p-4">
      <p class="text-[0.9rem] text-red-500">{errorMsg}</p>
    </div>
  {/if}

  {#if entry}
    <div
      class="overflow-y-auto rounded-[10px] border border-(--color-border) bg-(--color-card-bg) px-[1.1rem] py-4 text-[0.9rem] leading-[1.65]"
    >
      {#if entry.part_of_speech}
        <span
          class="mb-[0.4rem] inline-block text-[0.72rem] font-semibold tracking-[0.05em] uppercase text-(--color-accent)"
        >
          {entry.part_of_speech}
        </span>
      {/if}
      {#if entry.translation}
        <p class="mb-2 text-[1.05rem] font-semibold text-(--color-accent)">{entry.translation}</p>
      {/if}
      {#if entry.definition}
        <p class="mb-3 text-[0.95rem]">{entry.definition}</p>
      {/if}
      {#if entry.synonyms.length}
        <div class="mb-[0.35rem] text-[0.82rem] text-gray-500">
          <strong>Synonyme:</strong>
          {entry.synonyms.join(", ")}
        </div>
      {/if}
      {#if entry.typical_connections.length}
        <div class="mb-[0.35rem] text-[0.82rem] text-gray-500">
          <strong>Verbindungen:</strong>
          {entry.typical_connections.join(", ")}
        </div>
      {/if}
      <details class="mt-3">
        <summary class="cursor-pointer select-none text-[0.78rem] text-gray-400">Volltext</summary>
        <pre class="mt-1.5 overflow-wrap-break-word whitespace-pre-wrap text-[0.75rem] text-gray-300"
          >{entry.raw}</pre
        >
      </details>
    </div>
  {/if}
</div>
