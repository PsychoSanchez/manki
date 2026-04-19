export interface DictionaryEntry {
  raw: string;
  part_of_speech: string | null;
  definition: string | null;
  translation: string | null;
  synonyms: string[];
  typical_connections: string[];
}

export interface Word {
  id: number;
  original: string;
  translation: string;
  language: string;
  created_at: string;
  next_review_at: string;
}
