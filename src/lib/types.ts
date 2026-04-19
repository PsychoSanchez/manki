export interface DictionaryEntry {
  raw: string;
  part_of_speech: string | null;
  definition: string | null;
  translation: string | null;
  synonyms: string[];
  typical_connections: string[];
}

export interface Settings {
  animations_enabled: boolean;
  repetition_scheduling_enabled: boolean;
  difficult_word_frequency: number;
}

export interface Word {
  id: number;
  original: string;
  translation: string;
  language: string;
  created_at: string;
  next_review_at: string;
}
