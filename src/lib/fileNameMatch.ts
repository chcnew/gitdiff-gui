export function matchFiles(paths: string[], query: string) {
  const words = query.toLowerCase().trim().split(/\s+/);
  if (!query.trim()) return paths.slice(0, 100);
  return paths
    .map((path) => {
      const lower = path.toLowerCase();
      const name = lower.split("/").pop()!;
      let score = 0;
      for (const word of words) {
        if (lower.includes(word)) {
          score += name.startsWith(word) ? 100 : name.includes(word) ? 70 : 30;
        } else {
          let at = 0;
          for (const c of lower) if (c === word[at]) at++;
          if (at !== word.length) return { path, score: -1 };
          score += 5;
        }
      }
      return { path, score };
    })
    .filter((r) => r.score >= 0)
    .sort((a, b) => b.score - a.score || a.path.length - b.path.length)
    .slice(0, 100)
    .map((r) => r.path);
}
