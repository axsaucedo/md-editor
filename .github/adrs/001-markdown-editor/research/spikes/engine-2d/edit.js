// Spike 2: a page of Markdown on e2d, with a cursor. e2d edit.js FILE [glide]
// The file's text is the truth: each key changes src and cur, and the page is laid out from them again.
const FILE = args[0], GLIDE = args.includes("glide");
const BG = "#0b0912", INK = "#dcd9e6", DIM = "#8f8aa3", LINE = "#2a2340", BLUE = "#00b0ff", PINK = "#ff5e87", PURPLE = "#b070ff", CODE = "#d9c8ff";
const X0 = 104, RIGHT = 72, SIZE = 30, ROW = 46;
let src = readText(FILE).replace(/\n+$/, ""), cur = 0, insert = false, scroll = 0, goal = null, blocks = [], kept = new Map();
stage.background = BG;

// ---- measuring: e2d says how wide one text of one style is, and where the letters of one line stand ----
const widths = new Map();
const wide1 = (t, size, weight, fam) => { const k = fam + weight + "/" + size + "/" + t; let w = widths.get(k); if (w === undefined) widths.set(k, w = textWidth(t, size, weight, fam)); return w; };
// Spaces at the end of a text are not trusted to count, so they are added.
const wide = (t, f) => { const s = t.trimEnd(); return (s ? wide1(s, f.size, f.weight, f.fam) : 0) + (t.length - s.length) * (wide1("x x", f.size, f.weight, f.fam) - wide1("xx", f.size, f.weight, f.fam)); };
const font = (s, B) => s === "b" ? { size: B.size, weight: 700, fam: "", fill: "#ffffff" } : s === "c" ? { size: B.size * 0.84, weight: 450, fam: "mono", fill: CODE }
  : s === "l" ? { size: B.size, weight: B.weight, fam: "", fill: BLUE } : s === "m" ? { size: Math.min(B.size, SIZE), weight: 400, fam: "", fill: DIM } : { size: B.size, weight: B.weight, fam: "", fill: INK };

// ---- reading: the blocks of the file, and the letters of a block with their place in it and their style ----
function split(s) {
  const out = []; let at = 0, open = null;
  for (const line of s.split("\n")) {
    const from = at, to = at + line.length; at = to + 1;
    const last = out.at(-1), fence = /^\s*```/.test(line);
    if (open) { open.to = to; if (fence) open = null; continue; }
    if (fence) { out.push(open = { from, to, kind: "code" }); continue; }
    const h = /^(#+) /.exec(line);
    const kind = line.trim() === "" ? "blank" : h ? "h" + Math.min(h[1].length, 3) : /^\s*[-*] /.test(line) ? "li" : "p";
    if (kind === "p" && last && (last.kind === "p" || last.kind === "li") && last.to + 1 === from) last.to = to; else out.push({ from, to, kind });
  }
  for (const b of out) b.text = s.slice(b.from, b.to);
  return out;
}
const points = (t, a, b, f) => { for (let i = a; i < b;) { const c = String.fromCodePoint(t.codePointAt(i)); f(i, c === "\n" ? " " : c); i += c.length; } };
function parse(t, kind) {
  const L = [], spans = [];
  if (kind === "code") { const lines = t.split("\n"); let at = 0; lines.forEach((line, n) => { const mark = n === 0 || n === lines.length - 1 && /^\s*```/.test(line); points(t, at, at + line.length, (i, c) => L.push({ c, at: i, s: mark ? "m" : "c", of: mark ? 1 : 0, line: n })); at += line.length + 1; }); return { L, spans: [{ a: 0, b: t.length }], lines }; }
  const pre = kind[0] === "h" ? /^#+ /.exec(t) : kind === "li" ? /^\s*[-*] /.exec(t) : null;
  let at = pre ? pre[0].length : 0, m;
  if (pre) { spans.push({ a: 0, b: t.length }); points(t, 0, at, (i, c) => L.push({ c, at: i, s: "m", of: 1 })); }
  const re = /\*\*(.+?)\*\*|`([^`\n]+)`|\[([^\]\n]+)\]\(([^)\s]+)\)/g; re.lastIndex = at;
  while ((m = re.exec(t))) {
    points(t, at, m.index, (i, c) => L.push({ c, at: i, s: "n", of: 0 }));
    const end = m.index + m[0].length, [open, s, close] = m[1] !== undefined ? [2, "b", 2] : m[2] !== undefined ? [1, "c", 1] : [1, "l", m[4].length + 3];
    spans.push({ a: m.index, b: end }); const of = spans.length;
    points(t, m.index, end, (i, c) => { const mark = i < m.index + open || i >= end - close; L.push({ c, at: i, s: mark ? "m" : s, of: mark ? of : 0 }); });
    at = end;
  }
  points(t, at, t.length, (i, c) => L.push({ c, at: i, s: "n", of: 0 }));
  return { L, spans };
}
const BASE = { h1: { size: 72, weight: 700, row: 97, before: 8, after: 10 }, h2: { size: 50, weight: 700, row: 68, before: 56, after: 26 }, h3: { size: 38, weight: 700, row: 51, before: 36, after: 10 },
  p: { size: SIZE, weight: 400, row: ROW, before: 0, after: 0 }, li: { size: SIZE, weight: 400, row: ROW, before: 0, after: 0, x: 40 }, blank: { size: SIZE, weight: 400, row: 27, before: 0, after: 0 }, code: { size: SIZE, weight: 400, row: 40, before: 14, after: 14, x: 22 } };
const cjk = c => /[\u{3000}-\u{9fff}\u{ff00}-\u{ffef}]/u.test(c);

// ---- laying out: words go into rows, and each row into runs of one style, which is what e2d can draw ----
function lay(b, on, room) {
  const B = BASE[b.kind], P = parse(b.text, b.kind), shown = P.L.filter(l => !l.of || on.has(l.of)), rows = [[]];
  if (b.kind === "code") P.lines.forEach((_, n) => rows[n] = shown.filter(l => l.line === n));
  else {
    let x = 0, word = [];
    const flush = () => {
      if (!word.length) return;
      let w = 0, tight = 0;
      for (let i = 0; i < word.length;) { let j = i, t = ""; while (j < word.length && word[j].s === word[i].s) t += word[j++].c; const f = font(word[i].s, B); w += wide(t, f); tight += wide(t.trimEnd(), f); i = j; }
      if (x + tight > room - (B.x ?? 0) && rows.at(-1).length) { rows.push([]); x = 0; }
      rows.at(-1).push(...word); x += w; word = [];
    };
    for (const l of shown) { if (cjk(l.c)) flush(); word.push(l); if (l.c === " " || cjk(l.c)) flush(); }
    flush();
  }
  let y = B.before, at = 0;
  const out = rows.map((letters, n) => {
    const runs = []; let x = B.x ?? 0;
    for (const l of letters) { let r = runs.at(-1); if (!r || r.s !== l.s) runs.push(r = { s: l.s, text: "", ls: [], u: [], f: font(l.s, B) }); r.u.push(r.text.length); r.text += l.c; r.ls.push(l); }
    for (const r of runs) { const pad = r.s === "c" && b.kind !== "code" ? 7 : 0; r.x = x + pad; r.w = wide(r.text, r.f); x += r.w + 2 * pad; }
    if (b.kind === "code") at = n ? at + P.lines[n - 1].length + 1 : 0; else if (letters.length) at = letters[0].at;
    const row = { y, h: B.row, runs, at }; y += B.row; return row;
  });
  return { rows: out, height: y, B, here: on.size > 0 };
}
function update() {
  const room = stage.width - X0 - RIGHT, next = new Map(); let y = 36;
  blocks = split(src);
  for (const b of blocks) {
    const here = cur >= b.from && cur <= b.to, rel = cur - b.from, on = [];
    if (here) parse(b.text, b.kind).spans.forEach((s, i) => { if (b.kind === "code" || rel >= s.a && (rel < s.b || insert && rel === s.b)) on.push(i + 1); });
    const key = b.kind + room + "/" + on + "|" + b.text;
    b.laid = kept.get(key) ?? next.get(key) ?? lay(b, new Set(on), room); next.set(key, b.laid);
    b.y = y; y += b.laid.height + b.laid.B.after;
  }
  kept = next;
}

// ---- where a place of the file is on the page ----
function spot(b, row, r, i) { r.L ??= textLetters(r.text, r.f.size, r.f.weight, r.f.fam); const u = r.u[i], g = r.L.find(g => g.from <= u && u < g.to) ?? { x: r.w, width: 0, from: 0, to: 0 }; return { x: X0 + r.x + g.x, w: g.width || 14, y: b.y + row.y, h: row.h, c: r.text.slice(g.from, g.to), f: r.f }; }
function where(at) {
  const b = blocks.find(b => at >= b.from && at <= b.to) ?? blocks.at(-1), rel = at - b.from; let best = null;
  for (const row of b.laid.rows) for (const r of row.runs) for (let i = 0; i < r.ls.length; i++) { if (r.ls[i].at === rel) return { b, row, ...spot(b, row, r, i) }; if (r.ls[i].at < rel) best = [row, r, i]; }
  const row = b.laid.rows.findLast(r => r.at <= rel) ?? b.laid.rows[0];
  if (best && best[0] === row) { const p = spot(b, ...best); return { b, row, ...p, x: p.x + p.w, w: 14, c: "" }; }
  return { b, row, x: X0 + (b.laid.B.x ?? 0), w: 14, y: b.y + row.y, h: row.h, c: "", f: font("n", b.laid.B) };
}
function vertical(d) {
  const p = where(cur), all = blocks.flatMap(b => b.laid.rows.map(row => ({ b, row }))), t = all[all.findIndex(a => a.row === p.row && a.b === p.b) + d];
  if (!t) return;
  goal ??= p.x; let best = t.b.from + t.row.at, far = 1e9;
  for (const r of t.row.runs) for (let i = 0; i < r.ls.length; i++) { const q = spot(t.b, t.row, r, i), d = Math.abs(q.x - goal); if (d < far) { far = d; best = t.b.from + r.ls[i].at; } }
  cur = best;
}

// ---- drawing: a text node for each run, with boxes and lines under them. Only what is in the pane has nodes ----
const page = stage.add(group({})), box = rect({ fill: PINK, radius: 3 }), under = text({ fill: BG, text: "" }), cursor = group({}, [box, under]);
const base = (row, B) => row.y + row.h / 2 + B.size * 0.36;
function draw() {
  const H = stage.height, kids = [], p = where(cur);
  if (p.y - scroll < ROW) scroll = Math.max(0, p.y - ROW);
  if (p.y + p.h - scroll > H - ROW) scroll = p.y + p.h - H + ROW;
  for (const b of blocks) {
    const { rows, height, B, here } = b.laid;
    if (b.y + height < scroll - 100 || b.y > scroll + H + 100) continue;
    if (b.kind === "code") kids.push(rect({ x: X0, y: b.y + 4, width: stage.width - X0 - RIGHT, height: height - 8 + B.after, radius: 10, fill: "#120e1f", stroke: LINE, strokeWidth: 2 }));
    if (b.kind === "h2") kids.push(rect({ x: X0, y: b.y + height + 10, width: stage.width - X0 - RIGHT, height: 2, fill: LINE }));
    if (b.kind === "li" && !here) kids.push(circle({ x: X0 + 18, y: b.y + rows[0].y + ROW / 2, r: 5, fill: PURPLE }));
    for (const row of rows) for (const r of row.runs) {
      const line = b.y + base(row, B), inline = r.s === "c" && b.kind !== "code";
      if (inline) kids.push(rect({ x: X0 + r.x - 7, y: b.y + row.y + 4, width: r.w + 14, height: row.h - 8, radius: 8, fill: "#1a1430", stroke: LINE, strokeWidth: 2 }));
      if (r.s === "l") kids.push(rect({ x: X0 + r.x, y: line + 5, width: r.w, height: 2, fill: BLUE, alpha: 0.7 }));
      const t = { x: X0 + r.x, y: line - 0.98 * r.f.size, text: r.text, fontSize: r.f.size, fontWeight: r.f.weight, fill: b.kind === "h1" && r.s === "n" ? { type: "linear", x1: 0, y1: 0, x2: 1, y2: 0, stops: [[0, PURPLE], [0.45, BLUE], [1, PINK]] } : r.f.fill };
      if (r.f.fam) t.fontFamily = r.f.fam;
      kids.push(text(t));
    }
  }
  page.children = [...kids, cursor];
  box.set({ width: insert ? 3 : p.w, height: p.h - 6 });
  under.set({ text: insert ? "" : p.c, fontSize: p.f.size, fontWeight: p.f.weight, y: base({ y: 0, h: p.h }, { size: p.f.size }) - 3 - 0.98 * p.f.size });
  if (p.f.fam) under.fontFamily = p.f.fam; else delete under.fontFamily;
  if (GLIDE) { cursor.to({ x: p.x, y: p.y + 3 }, 90); page.to({ y: -scroll }, 150); } else { cursor.set({ x: p.x, y: p.y + 3 }); page.y = -scroll; }
}

// ---- keys: h j k l, i and a, and in insert mode letters, Backspace, Enter and Escape ----
const back = i => i - (i > 1 && src.charCodeAt(i - 1) >> 10 === 0x37 ? 2 : 1), ahead = i => i + (src.codePointAt(i) > 0xffff ? 2 : 1);
on("key", e => {
  const k = e.key, b = where(cur).b;
  if (k !== "j" && k !== "k" || insert) goal = null;
  if (insert) {
    if (k === "Escape") { insert = false; if (cur > b.from) cur = back(cur); }
    else if (k === "Backspace") { if (cur > 0) { const a = back(cur); src = src.slice(0, a) + src.slice(cur); cur = a; } }
    else { const c = k === "Enter" ? "\n" : k === "Space" ? " " : [...k].length === 1 ? k : ""; src = src.slice(0, cur) + c + src.slice(cur); cur += c.length; }
  } else if (k === "h") { if (cur > b.from) cur = back(cur); }
  else if (k === "l") { if (ahead(cur) < b.to) cur = ahead(cur); }
  else if (k === "j") vertical(1);
  else if (k === "k") vertical(-1);
  else if (k === "i") insert = true;
  else if (k === "a") { insert = true; if (cur < b.to) cur = ahead(cur); }
  else if (k === "q") quit();
  update(); draw();
});
on("resize", () => { update(); draw(); });
update(); draw();
