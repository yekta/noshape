// read-only observer: pointermove times + preselection (mt) / selection (h$, b7) changes per rAF; returns the log since the last call
return await page.evaluate(() => {
  const sm = () => window.__wr(window.__uipSelMod);
  const ids = f => { try { const l = sm()[f](); const a = l && l.models ? l.models : (l || []); return a.map(m => m.selectionId || (m.getId && m.getId()) || '?').join(','); } catch (e) { return 'err'; } };
  const sig = () => ids('mt') + '|' + ids('h$') + '|' + ids('b7');
  if (!window.__hl) { window.__hl = { mv: [], ch: [] }; addEventListener('pointermove', e => { const h = window.__hl; h.mv.push([performance.now(), e.clientX, e.clientY]); if (h.mv.length > 50) h.mv.shift(); }, true);
    let last = sig(); const loop = () => { const c = sig(); if (c !== last) { window.__hl.ch.push([performance.now(), c]); last = c; if (window.__hl.ch.length > 50) window.__hl.ch.shift(); } requestAnimationFrame(loop); }; requestAnimationFrame(loop); }
  const h = window.__hl; const r = { now: performance.now(), mv: h.mv.slice(-12), ch: h.ch.slice(), cur: sig() }; h.mv = []; h.ch = []; return r;
});
