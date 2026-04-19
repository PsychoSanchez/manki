import { invoke } from "@tauri-apps/api/core";
import type { DictionaryEntry, Settings, Word } from "./types";

export function lookupWord(word: string): Promise<DictionaryEntry> {
  return invoke("lookup_word", { word });
}

export function saveWord(word: string, translation: string): Promise<void> {
  return invoke("save_word", { word, translation });
}

export function getHistory(): Promise<Word[]> {
  return invoke("get_history");
}

export function getCardsForReview(): Promise<Word[]> {
  return invoke("get_cards_for_review");
}

export function markReview(wordId: number, remembered: boolean): Promise<void> {
  return invoke("mark_review", { wordId, remembered });
}

export function removeFromReviewAndBlock(wordId: number): Promise<void> {
  return invoke("remove_from_review_and_block", { wordId });
}

export function getSettings(): Promise<Settings> {
  return invoke("get_settings");
}

export function saveSettings(settings: Settings): Promise<void> {
  return invoke("save_settings", { settings });
}
