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
    void currentIndex;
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
        doneMessage = `Session complete — ${cards.length} card${cards.length !== 1 ? "s" : ""} reviewed.`;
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
        doneMessage = `Session complete — ${cards.length} card${cards.length !== 1 ? "s" : ""}.`;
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
    <p class="mt-12 text-center font-['DM_Mono'] text-[0.88rem] text-[#7a6e5e]">Loading…</p>
  {:else if errorMsg}
    <p class="mt-12 text-center font-['DM_Mono'] text-[0.88rem] text-[#b5524f]">Error: {errorMsg}</p>
  {:else if done}
    <div class="mt-16 text-center">
      <p class="font-['Cormorant_Garamond'] text-[1.5rem] font-semibold text-[#e4dece]">Session complete.</p>
      <p class="mt-2 font-['DM_Mono'] text-[0.85rem] text-[#7a6e5e]">{doneMessage}</p>
    </div>
  {:else if cards.length === 0}
    <div class="mt-16 text-center">
      <p class="font-['Cormorant_Garamond'] text-[1.5rem] font-semibold text-[#e4dece]">All caught up.</p>
      <p class="mt-2 font-['DM_Mono'] text-[0.85rem] text-[#7a6e5e]">No cards due for review.</p>
    </div>
  {:else}
    <div class="relative flex h-full min-h-0 w-full flex-1 flex-col">
      <!-- Remove & block — editorial footnote style -->
      <button
        type="button"
        onclick={handleRemoveAndBlock}
        disabled={!canGrade}
        title={gradingAllowed ? "Remove this word from reviews and block it" : "Available in a moment"}
        class="absolute top-0 right-0 z-10 cursor-pointer font-['DM_Mono'] text-[0.72rem] tracking-[0.06em] uppercase text-[#6b6354] underline underline-offset-2 transition-colors hover:text-[#a89880] disabled:cursor-not-allowed disabled:opacity-30"
      >
        remove &amp; block
      </button>

      <div class="flex min-h-0 flex-1 flex-col items-center overflow-y-auto pt-8">
        <!-- Counter -->
        <p class="mb-5 font-['DM_Mono'] text-[0.78rem] tracking-[0.08em] text-[#6b6354]">
          {currentIndex + 1} / {cards.length}
        </p>

        <!-- Flashcard -->
        <!-- svelte-ignore a11y_click_events_have_key_events Space/Enter handled by @tanstack/svelte-hotkeys -->
        <div
          class="flashcard relative mb-4 h-[220px] w-[340px] cursor-pointer"
          style="box-shadow: 0 8px 40px rgba(0,0,0,0.55), 0 1px 0 #2a2720;"
          class:flashcard-flipped={flipped}
          onclick={toggleFlip}
          role="button"
          tabindex="0"
          aria-label="Flashcard — click to reveal translation"
        >
          <div class="flashcard-inner">
            <!-- Front: word -->
            <div class="flashcard-face flashcard-front-face bg-[#181612]">
              <div class="flex flex-col items-center gap-3">
                <span class="font-['Cormorant_Garamond'] text-[2.2rem] font-bold leading-none text-[#e4dece]">
                  {currentCard?.original ?? ""}
                </span>
                <span class="font-['DM_Mono'] text-[0.68rem] tracking-[0.12em] uppercase text-[#4a4234]">
                  tap to reveal
                </span>
              </div>
            </div>
            <!-- Back: translation -->
            <div class="flashcard-face flashcard-back-face bg-[color:var(--color-accent)]">
              <p class="font-['Lora'] text-[1.05rem] leading-relaxed text-[#1a1712]">
                {currentCard?.translation ?? ""}
              </p>
            </div>
          </div>
        </div>

        <!-- Keyboard hint -->
        <p class="mb-5 font-['DM_Mono'] text-[0.75rem] tracking-[0.02em] text-[#5a5040]">
          {#if gradingAllowed}
            space flips · 1/← forgot · 2/→ remembered
          {:else}
            grading unlocks in a moment
          {/if}
        </p>

        <!-- Action buttons -->
        <div class="flex gap-3">
          <button
            type="button"
            disabled={!canGrade}
            onclick={onForgotPressed}
            title={gradingAllowed
              ? pendingForgotReview
                ? "Record Forgot and go to next card"
                : "Show answer, then press again to continue"
              : "Available in a moment"}
            class="cursor-pointer border border-[#b5524f] bg-transparent px-7 py-2.5 font-['DM_Mono'] text-[0.8rem] tracking-[0.08em] uppercase text-[#b5524f] transition-opacity hover:opacity-80 disabled:cursor-not-allowed disabled:opacity-25"
          >
            {pendingForgotReview ? "confirm" : "forgot"}
          </button>
          <button
            type="button"
            disabled={!canGrade}
            onclick={() => handleReview(true)}
            title={gradingAllowed ? undefined : "Available in a moment"}
            class="cursor-pointer border border-[#6a9e58] bg-transparent px-7 py-2.5 font-['DM_Mono'] text-[0.8rem] tracking-[0.08em] uppercase text-[#6a9e58] transition-opacity hover:opacity-80 disabled:cursor-not-allowed disabled:opacity-25"
          >
            remembered
          </button>
        </div>
      </div>
    </div>
  {/if}
</div>
