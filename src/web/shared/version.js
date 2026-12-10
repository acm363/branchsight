const parse = version => version?.match(/^v?(\d+)\.(\d+)\.(\d+)$/)?.slice(1).map(Number);

export function newerVersion(tag, current) {
  const latest = parse(tag), running = parse(current);
  if (!latest || !running) return null;
  const i = latest.findIndex((n, k) => n !== running[k]);
  return i >= 0 && latest[i] > running[i] ? latest.join('.') : null;
}
