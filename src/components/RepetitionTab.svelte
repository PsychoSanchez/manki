<script lang="ts">
  import { getCardsForReview, markReview } from "../lib/tauri";
  import type { Word } from "../lib/types";

  let cards = $state<Word[]>([]);
  let currentIndex = $state(0);
  let flipped = $state(false);
  let done = $state(false);
  let doneMessage = $state("");
  let errorMsg = $state<string | null>(null);
  let loaded = $state(false);

  export async function load() {
    cards = [];
    currentIndex = 0;
    flipped = false;
    done = false;
    errorMsg = null;
    loaded = false;

    try {
      cards = await getCardsForReview();
      loaded = true;
    } catch (err) {
      errorMsg = String(err);
      loaded = true;
    }
  }

  function toggleFlip() {
    flipped = !flipped;
  }

  async function handleReview(remembered: boolean) {
    const card = cards[currentIndex];
    try {
      await markReview(card.id, remembered);
      currentIndex++;
      flipped = false;
      if (currentIndex >= cards.length) {
        done = true;
        doneMessage = `Session complete! ${cards.length} card${cards.length !== 1 ? "s" : ""} reviewed.`;
      }
    } catch (err) {
      console.error("mark_review error:", err);
    }
  }

  let currentCard = $derived(cards[currentIndex]);
</script>

<div class="flex h-full flex-col items-center">
  {#if !loaded}
    <p class="mt-12 text-center text-[0.95rem] text-gray-400">Loading…</p>
  {:else if errorMsg}
    <p class="mt-12 text-center text-[0.95rem] text-gray-400">Error: {errorMsg}</p>
  {:else if done}
    <p class="mt-12 text-center text-[0.95rem] text-gray-400">{doneMessage}</p>
  {:else if cards.length === 0}
    <p class="mt-12 text-center text-[0.95rem] text-gray-400">
      No cards due for review. Come back later!
    </p>
  {:else}
    <p class="mb-4 text-[0.85rem] text-gray-400">
      Card {currentIndex + 1} of {cards.length}
    </p>

    <!-- Flashcard -->
    <div
      class="flashcard mb-3 h-[190px] w-[320px] cursor-pointer shadow-[0_4px_18px_rgba(0,0,0,0.1)] [perspective:1000px]"
      class:flashcard-flipped={flipped}
      onclick={toggleFlip}
      role="button"
      tabindex="0"
      onkeydown={(e) => e.key === "Enter" || e.key === " " ? toggleFlip() : undefined}
      aria-label="Flashcard — click to reveal translation"
    >
      <div class="flashcard-inner">
        <div class="flashcard-face bg-(--color-card-bg) text-[1.6rem] font-bold text-gray-800 dark:text-gray-100">
          {currentCard?.original ?? ""}
        </div>
        <div class="flashcard-face flashcard-back-face bg-(--color-accent) text-[0.88rem] leading-[1.55] text-white">
          {currentCard?.translation ?? ""}
        </div>
      </div>
    </div>

    <p class="mb-4 text-[0.78rem] text-gray-300">Click card to reveal definition</p>

    {#if flipped}
      <div class="flex gap-3">
        <button
          onclick={() => handleReview(false)}
          class="cursor-pointer rounded-lg bg-red-500 px-7 py-2.5 text-[0.95rem] font-semibold text-white transition-opacity hover:opacity-85"
        >
          Forgot
        </button>
        <button
          onclick={() => handleReview(true)}
          class="cursor-pointer rounded-lg bg-green-500 px-7 py-2.5 text-[0.95rem] font-semibold text-white transition-opacity hover:opacity-85"
        >
          Remembered
        </button>
      </div>
    {/if}
  {/if}
</div>
