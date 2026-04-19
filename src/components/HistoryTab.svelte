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
    <p class="mt-12 text-center font-['DM_Mono'] text-[0.88rem] text-[#7a6e5e]">Loading…</p>
  {:else if errorMsg}
    <p class="mt-12 text-center font-['DM_Mono'] text-[0.88rem] text-[#b5524f]">Error: {errorMsg}</p>
  {:else if words.length === 0}
    <p class="mt-12 text-center font-['DM_Mono'] text-[0.88rem] text-[#7a6e5e]">No words yet. Search for something.</p>
  {:else}
    <ul class="list-none">
      {#each words as word (word.id)}
        <li class="flex items-baseline justify-between gap-4 border-b border-[#2a2720] py-3">
          <span class="shrink-0 font-['Cormorant_Garamond'] text-[1.25rem] font-semibold text-[#e4dece]">
            {word.original}
          </span>
          <span class="max-w-[60%] overflow-hidden text-ellipsis whitespace-nowrap font-['DM_Mono'] text-[0.82rem] text-[#a89880]">
            {word.translation}
          </span>
        </li>
      {/each}
    </ul>
  {/if}
</div>
