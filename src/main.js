const { invoke } = window.__TAURI__.core;

// ---- Tab switching ----
document.querySelectorAll('.tab-btn').forEach(btn => {
  btn.addEventListener('click', () => {
    const target = btn.dataset.tab;
    document.querySelectorAll('.tab-btn').forEach(b => b.classList.remove('active'));
    document.querySelectorAll('.tab-panel').forEach(p => p.classList.remove('active'));
    btn.classList.add('active');
    document.getElementById(`tab-${target}`).classList.add('active');
    if (target === 'history') loadHistory();
    if (target === 'repetition') loadRepetition();
  });
});

// ---- Debounce ----
function debounce(fn, ms) {
  let timer;
  return (...args) => {
    clearTimeout(timer);
    timer = setTimeout(() => fn(...args), ms);
  };
}

// ---- SEARCH TAB ----
const searchInput   = document.getElementById('search-input');
const statusEl      = document.getElementById('search-status');
const definitionBox = document.getElementById('definition-box');
const savedBadge    = document.getElementById('saved-badge');

const handleSearch = debounce(async (raw) => {
  const word = raw.trim();
  if (!word) {
    definitionBox.classList.add('hidden');
    savedBadge.classList.add('hidden');
    statusEl.textContent = '';
    return;
  }

  statusEl.textContent = 'Looking up…';
  savedBadge.classList.add('hidden');
  definitionBox.classList.add('hidden');

  try {
    const definition = await invoke('lookup_word', { word });
    definitionBox.textContent = definition;
    definitionBox.classList.remove('hidden');
    statusEl.textContent = '';

    // Use first non-empty line as the card "translation" (the short summary)
    const shortDef = definition.split('\n').find(l => l.trim()) || definition.slice(0, 300);
    await invoke('save_word', { word, translation: shortDef.slice(0, 300) });
    savedBadge.classList.remove('hidden');
  } catch (err) {
    definitionBox.textContent = String(err);
    definitionBox.classList.remove('hidden');
    statusEl.textContent = '';
  }
}, 350);

searchInput.addEventListener('input', e => handleSearch(e.target.value));

// ---- HISTORY TAB ----
async function loadHistory() {
  const list  = document.getElementById('history-list');
  const empty = document.getElementById('history-empty');
  try {
    const words = await invoke('get_history');
    list.innerHTML = '';
    if (words.length === 0) {
      empty.classList.remove('hidden');
      list.classList.add('hidden');
    } else {
      empty.classList.add('hidden');
      list.classList.remove('hidden');
      words.forEach(w => {
        const li = document.createElement('li');
        li.innerHTML = `
          <span class="word-original">${escapeHtml(w.original)}</span>
          <span class="word-translation">${escapeHtml(w.translation)}</span>
        `;
        list.appendChild(li);
      });
    }
  } catch (err) {
    empty.textContent = `Error: ${err}`;
    empty.classList.remove('hidden');
    list.classList.add('hidden');
  }
}

// ---- REPETITION TAB ----
let reviewCards = [];
let currentIndex = 0;

async function loadRepetition() {
  const reviewArea  = document.getElementById('review-area');
  const reviewEmpty = document.getElementById('review-empty');
  const flashcard   = document.getElementById('flashcard');
  const actions     = document.getElementById('review-actions');

  flashcard.classList.remove('flipped');
  actions.classList.add('hidden');

  try {
    reviewCards = await invoke('get_cards_for_review');
    currentIndex = 0;

    if (reviewCards.length === 0) {
      reviewEmpty.textContent = 'No cards due for review. Come back later!';
      reviewEmpty.classList.remove('hidden');
      reviewArea.classList.add('hidden');
    } else {
      reviewEmpty.classList.add('hidden');
      reviewArea.classList.remove('hidden');
      document.getElementById('card-total').textContent = reviewCards.length;
      showCard(0);
    }
  } catch (err) {
    reviewEmpty.textContent = `Error: ${err}`;
    reviewEmpty.classList.remove('hidden');
    reviewArea.classList.add('hidden');
  }
}

function showCard(index) {
  const card    = reviewCards[index];
  const flashcard = document.getElementById('flashcard');
  const actions   = document.getElementById('review-actions');

  flashcard.classList.remove('flipped');
  actions.classList.add('hidden');

  document.getElementById('card-original').textContent    = card.original;
  document.getElementById('card-translation').textContent = card.translation;
  document.getElementById('card-current').textContent     = index + 1;
}

document.getElementById('flashcard').addEventListener('click', () => {
  const flashcard = document.getElementById('flashcard');
  const actions   = document.getElementById('review-actions');
  flashcard.classList.toggle('flipped');
  if (flashcard.classList.contains('flipped')) {
    actions.classList.remove('hidden');
  } else {
    actions.classList.add('hidden');
  }
});

async function handleReview(remembered) {
  const card = reviewCards[currentIndex];
  try {
    await invoke('mark_review', { wordId: card.id, remembered });
    currentIndex++;
    if (currentIndex < reviewCards.length) {
      showCard(currentIndex);
    } else {
      document.getElementById('review-area').classList.add('hidden');
      const empty = document.getElementById('review-empty');
      empty.textContent = `Session complete! ${reviewCards.length} card${reviewCards.length !== 1 ? 's' : ''} reviewed.`;
      empty.classList.remove('hidden');
    }
  } catch (err) {
    console.error('mark_review error:', err);
  }
}

document.getElementById('btn-remembered').addEventListener('click', () => handleReview(true));
document.getElementById('btn-forgot').addEventListener('click',      () => handleReview(false));

// ---- Utility ----
function escapeHtml(str) {
  return String(str)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}
