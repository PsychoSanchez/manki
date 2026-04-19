<script lang="ts">
  import { getHistory } from "../lib/tauri";
  import type { Word } from "../lib/types";

  let words = $state<Word[]>([]);
  let errorMsg = $state<string | null>(null);
  let loaded = $state(false);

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
</script>

<div class="h-full overflow-y-auto">
  {#if !loaded}
    <p class="mt-12 text-center text-[0.95rem] text-gray-400">Loading…</p>
  {:else if errorMsg}
    <p class="mt-12 text-center text-[0.95rem] text-gray-400">Error: {errorMsg}</p>
  {:else if words.length === 0}
    <p class="mt-12 text-center text-[0.95rem] text-gray-400">No words yet. Search for something!</p>
  {:else}
    <ul class="list-none">
      {#each words as word (word.id)}
        <li
          class="flex items-baseline justify-between gap-4 border-b border-(--color-border) py-[0.7rem]"
        >
          <span class="shrink-0 font-semibold">{word.original}</span>
          <span class="max-w-[60%] overflow-hidden text-ellipsis whitespace-nowrap text-[0.88rem] text-gray-500">
            {word.translation}
          </span>
        </li>
      {/each}
    </ul>
  {/if}
</div>
