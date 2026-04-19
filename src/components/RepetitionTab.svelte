<script lang="ts">
  import { createHotkeys } from "@tanstack/svelte-hotkeys";
  import { getCardsForReview, markReview, removeFromReviewAndBlock } from "../lib/tauri";
  import type { Word } from "../lib/types";

  interface Props {
    active?: boolean;
  }
  let { active = true }: Props = $props();

  let cards = $state<Word[]>([]);
  let currentIndex = $state(0);
  let flipped = $state(false);
  let done = $state(false);
  let doneMessage = $state("");
  let errorMsg = $state<string | null>(null);
  let loaded = $state(false);
  /** After landing on a card, wait 1s before grading or remove & block (avoid mis-clicks). Flip stays available. */
  let gradingAllowed = $state(true);
  /** Forgot is two-step: flip to study the answer, then confirm to record and advance. */
  let pendingForgotReview = $state(false);

  export async function load() {
    cards = [];
    currentIndex = 0;
    flipped = false;
    pendingForgotReview = false;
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

  $effect(() => {
    if (!loaded || errorMsg !== null || done || cards.length === 0) {
      gradingAllowed = true;
      return;
    }
    const _idx = currentIndex;
    gradingAllowed = false;
    const id = window.setTimeout(() => {
      gradingAllowed = true;
    }, 1000);
    return () => window.clearTimeout(id);
  });

  function toggleFlip() {
    flipped = !flipped;
  }

  function onForgotPressed() {
    if (!gradingAllowed) return;
    if (pendingForgotReview) {
      void handleReview(false);
      return;
    }
    if (!flipped) {
      flipped = true;
    }
    pendingForgotReview = true;
  }

  async function handleReview(remembered: boolean) {
    if (!gradingAllowed) return;
    const card = cards[currentIndex];
    try {
      await markReview(card.id, remembered);
      currentIndex++;
      flipped = false;
      pendingForgotReview = false;
      if (currentIndex >= cards.length) {
        done = true;
        doneMessage = `Session complete! ${cards.length} card${cards.length !== 1 ? "s" : ""} reviewed.`;
      }
    } catch (err) {
      console.error("mark_review error:", err);
    }
  }

  async function handleRemoveAndBlock() {
    if (!gradingAllowed) return;
    const card = cards[currentIndex];
    try {
      await removeFromReviewAndBlock(card.id);
      currentIndex++;
      flipped = false;
      pendingForgotReview = false;
      if (currentIndex >= cards.length) {
        done = true;
        doneMessage = `Session complete! ${cards.length} card${cards.length !== 1 ? "s" : ""}.`;
      }
    } catch (err) {
      console.error("remove_from_review_and_block error:", err);
    }
  }

  let currentCard = $derived(cards[currentIndex]);

  let sessionActive = $derived(
    active && loaded && errorMsg === null && !done && cards.length > 0,
  );

  let canGrade = $derived(sessionActive && gradingAllowed);

  createHotkeys(
    () => [
      {
        hotkey: "Space",
        callback: () => toggleFlip(),
        options: () => ({
          enabled: sessionActive,
          meta: { name: "Flip card", description: "Show or hide translation" },
        }),
      },
      {
        hotkey: "Enter",
        callback: () => toggleFlip(),
        options: () => ({
          enabled: sessionActive,
          meta: { name: "Flip card", description: "Show or hide translation" },
        }),
      },
      {
        hotkey: "1",
        callback: () => onForgotPressed(),
        options: () => ({
          enabled: canGrade,
          meta: {
            name: "Forgot",
            description: "Flip to review answer, then press again to record and continue",
          },
        }),
      },
      {
        hotkey: "ArrowLeft",
        callback: () => onForgotPressed(),
        options: () => ({
          enabled: canGrade,
          meta: {
            name: "Forgot",
            description: "Flip to review answer, then press again to record and continue",
          },
        }),
      },
      {
        hotkey: "2",
        callback: () => void handleReview(true),
        options: () => ({
          enabled: canGrade,
          meta: { name: "Remembered", description: "Mark as remembered" },
        }),
      },
      {
        hotkey: "ArrowRight",
        callback: () => void handleReview(true),
        options: () => ({
          enabled: canGrade,
          meta: { name: "Remembered", description: "Mark as remembered" },
        }),
      },
    ],
    () => ({ preventDefault: true }),
  );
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
    <div class="relative flex h-full min-h-0 w-full flex-1 flex-col">
      <button
        type="button"
        onclick={handleRemoveAndBlock}
        disabled={!canGrade}
        title={gradingAllowed ? "Remove this word from reviews and block it" : "Available in a moment"}
        class="absolute top-0 right-0 z-10 max-w-[11rem] cursor-pointer rounded border border-(--color-border) bg-(--color-card-bg) px-2 py-1 text-left text-[0.7rem] leading-snug text-gray-500 underline-offset-2 hover:text-gray-700 disabled:cursor-not-allowed disabled:opacity-40 dark:hover:text-gray-300"
      >
        Remove &amp; block
      </button>

      <div class="flex min-h-0 flex-1 flex-col items-center overflow-y-auto pt-8">
        <p class="mb-4 text-[0.85rem] text-gray-400">
          Card {currentIndex + 1} of {cards.length}
        </p>

        <!-- Flashcard — no preserve-3d anywhere; each face uses perspective() inline -->
        <!-- svelte-ignore a11y_click_events_have_key_events Space/Enter handled by @tanstack/svelte-hotkeys -->
        <div
          class="flashcard relative mb-3 h-[190px] w-[320px] cursor-pointer shadow-[0_4px_18px_rgba(0,0,0,0.1)]"
          class:flashcard-flipped={flipped}
          onclick={toggleFlip}
          role="button"
          tabindex="0"
          aria-label="Flashcard — click to reveal translation"
        >
          <div class="flashcard-inner">
            <div class="flashcard-face flashcard-front-face bg-(--color-card-bg) text-[1.6rem] font-bold text-gray-800 dark:text-gray-100">
              {currentCard?.original ?? ""}
            </div>
            <div class="flashcard-face flashcard-back-face bg-(--color-accent) text-[0.88rem] leading-[1.55] text-white">
              {currentCard?.translation ?? ""}
            </div>
          </div>
        </div>

        <p class="mb-4 max-w-[320px] text-center text-[0.78rem] text-gray-300">
          {#if gradingAllowed}
            Space / Enter flips the card. <strong>Forgot</strong> shows the answer to study; press it again (or 1 / ←)
            when you are ready to move on. <strong>Remembered</strong> (2 / →) records immediately.
          {:else}
            Get ready… Forgot / Remembered unlock in a second on each new card (you can still flip the card).
          {/if}
        </p>

        <div class="flex gap-3">
          <button
            type="button"
            disabled={!canGrade}
            onclick={onForgotPressed}
            title={gradingAllowed ? (pendingForgotReview ? "Record Forgot and go to next card" : "Show answer, then press again to continue") : "Available in a moment"}
            class="cursor-pointer rounded-lg bg-red-500 px-7 py-2.5 text-[0.95rem] font-semibold text-white transition-opacity hover:opacity-85 disabled:cursor-not-allowed disabled:opacity-45"
          >
            {pendingForgotReview ? "Next card" : "Forgot"}
          </button>
          <button
            type="button"
            disabled={!canGrade}
            onclick={() => handleReview(true)}
            title={gradingAllowed ? undefined : "Available in a moment"}
            class="cursor-pointer rounded-lg bg-green-500 px-7 py-2.5 text-[0.95rem] font-semibold text-white transition-opacity hover:opacity-85 disabled:cursor-not-allowed disabled:opacity-45"
          >
            Remembered
          </button>
        </div>
      </div>
    </div>
  {/if}
</div>
