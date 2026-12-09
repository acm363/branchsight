import { $ } from '../shared/dom.js';
import { onLocaleChange, t } from '../shared/i18n.js';
import { prefs } from '../shared/prefs.js';
import { newerVersion } from '../shared/version.js';

const LATEST_RELEASE = 'https://api.github.com/repos/acm363/branchsight/releases/latest';
// GitHub allows 60 unauthenticated API requests an hour per address.
const RECHECK_MS = 24 * 60 * 60 * 1000;
const POLL_MS = 60 * 60 * 1000;

let running = null;
let available = null;

const enabled = () => prefs.get('checkUpdates') ?? true;

async function latestTag() {
  const cached = prefs.get('latestRelease');
  if (cached && Date.now() - cached.at < RECHECK_MS) return cached.tag;
  const reply = await fetch(LATEST_RELEASE, { signal: AbortSignal.timeout(10_000) });
  if (!reply.ok) return null;
  const { tag_name: tag } = await reply.json();
  prefs.set('latestRelease', { at: Date.now(), tag });
  return tag;
}

function show() {
  const notice = $('update');
  notice.hidden = !available;
  notice.textContent = available ? t('update.available', { version: available }) : '';
  $('mainmenu').classList.toggle('has-update', Boolean(available));
  $('update-banner').hidden = !available || prefs.get('hiddenUpdate') === available;
  $('update-banner-text').textContent = notice.textContent;
}

async function check() {
  const tag = enabled() ? await latestTag().catch(() => null) : null;
  available = enabled() ? newerVersion(tag, running) : null;
  show();
}

export function start(version) {
  running = version;
  $('check-updates').checked = enabled();
  check();
  setInterval(check, POLL_MS);
}

$('check-updates').addEventListener('change', e => {
  prefs.set('checkUpdates', e.target.checked);
  check();
});

$('update-hide').addEventListener('click', () => {
  prefs.set('hiddenUpdate', available);
  show();
});

onLocaleChange(show);
