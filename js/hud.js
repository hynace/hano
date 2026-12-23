// 화면 표시: 나침반, 미니맵, 조준경 레티클, 알림
const $ = i => document.getElementById(i), won = n => '₩' + n.toLocaleString('ko-KR'), esc = s => String(s).replace(/[&<>"]/g, c => `&#${c.charCodeAt(0)};`);
const Hud = {
  t: {}, _v: V3(),
  txt(el, h) { if (el._h !== h) { el._h = h; el.innerHTML = h; } },
  pop(id, html, s) { const e = $(id); if (html !== null) e.innerHTML = html; e.style.opacity = 1; this.t[id] = s; },
  say(t, s = 3) { this.pop('msg', esc(t), s); },
  tick(dt) { for (const k in this.t) if ((this.t[k] -= dt) < 0) { $(k).style.opacity = 0; delete this.t[k]; } for (const [id, r] of [['hurt', 1.5], ['dir', .8]]) { const o = +$(id).style.opacity; if (o > 0) $(id).style.opacity = Math.max(0, o - dt * r); } },
  feed(a, w, b, me) { const d = document.createElement('div'); if (me) d.className = 'me'; d.textContent = `${a}  [${w}]  ${b}`; $('feed').append(d); while ($('feed').children.length > 5) $('feed').firstChild.remove(); setTimeout(() => d.remove(), 7000); },
  compass(yaw) {
    const c = $('comp'), x = c.getContext('2d'), W = c.width; x.clearRect(0, 0, W, 68); const deg = ((-yaw * 57.2958) % 360 + 360) % 360, k = W / 130, N = { 0: 'N', 45: 'NE', 90: 'E', 135: 'SE', 180: 'S', 225: 'SW', 270: 'W', 315: 'NW' }; x.textAlign = 'center'; x.shadowColor = '#000'; x.shadowBlur = 5; x.fillStyle = '#fff';
    for (let a = Math.ceil((deg - 62) / 5) * 5; a <= deg + 62; a += 5) { const X = W / 2 + (a - deg) * k, m = (a % 360 + 360) % 360; x.globalAlpha = 1 - Math.abs(a - deg) / 75; if (m % 15 === 0) { x.font = N[m] ? '900 27px "Gothic A1",sans-serif' : '700 21px "Gothic A1",sans-serif'; x.fillText(N[m] || m, X, 34); x.fillRect(X - 1, 42, 2, 10); } else x.fillRect(X - 1, 42, 2, 6); } x.globalAlpha = 1; x.fillStyle = '#f0b429'; x.beginPath(); x.moveTo(W / 2, 54); x.lineTo(W / 2 - 7, 66); x.lineTo(W / 2 + 7, 66); x.fill();
  },
  // 파란 원은 자기장, 흰 원은 다음 안전구역
  drawMap(c, P, span, z, marks) {
    const x = c.getContext('2d'), S = c.width, k = S / span, full = span > 400, cx = full ? 0 : P.p.x, cz = full ? 0 : P.p.z, X = v => (v - cx) * k + S / 2, Y = v => (v - cz) * k + S / 2; x.fillStyle = '#345868'; x.fillRect(0, 0, S, S); x.drawImage(World.map, X(-World.SIZE / 2), Y(-World.SIZE / 2), World.SIZE * k, World.SIZE * k);
    x.save(); x.beginPath(); x.rect(0, 0, S, S); x.arc(X(z.x), Y(z.z), Math.max(0, z.r * k), 0, 7, true); x.fillStyle = 'rgba(40,90,220,.28)'; x.fill('evenodd'); x.restore(); const ring = (a, b, r, col) => { x.strokeStyle = col; x.lineWidth = full ? 3 : 4; x.beginPath(); x.arc(X(a), Y(b), r * k, 0, 7); x.stroke(); }; ring(z.x, z.z, z.r, '#3d7bff'); if (z.nr) ring(z.nx, z.nz, z.nr, '#fff');
    for (const m of marks) { let a = X(m.x), b = Y(m.z); if (!full) { a = clamp(a, 12, S - 12); b = clamp(b, 12, S - 12); } x.fillStyle = m.c; x.save(); x.translate(a, b); x.rotate(m.d ? .785 : 0); x.fillRect(-7, -7, 14, 14); x.restore(); }
    x.save(); x.translate(X(P.p.x), Y(P.p.z)); x.rotate(-P.yaw); x.fillStyle = '#ffd21f'; x.strokeStyle = '#000'; x.lineWidth = 2; x.beginPath(); x.moveTo(0, -15); x.lineTo(10, 11); x.lineTo(0, 5); x.lineTo(-10, 11); x.closePath(); x.fill(); x.stroke(); x.restore();
  },
  reticle(id, rear, mag, zero) {
    const L = (a, b, c, d, w = .5) => `<line x1="${a}" y1="${b}" x2="${c}" y2="${d}" stroke-width="${w}"/>`; let h = ''; if (id === 'x4') { h = L(-95, 0, -9, 0) + L(9, 0, 95, 0) + L(0, 9, 0, 60) + '<path d="M0 0L-4 7M0 0L4 7" stroke="#e02a18" stroke-width="1.1" fill="none"/>'; for (let i = 1; i < 5; i++) h += L(-7 + i, 9 + i * 9, 7 - i, 9 + i * 9); }
    else { h = L(-95, 0, -30, 0, 1.8) + L(30, 0, 95, 0, 1.8) + L(0, 30, 0, 95, 1.8) + L(-30, 0, 30, 0, .35) + L(0, -95, 0, 30, .35); for (let i = 1; i < 6; i++) h += L(-1.8, i * 5, 1.8, i * 5, .4) + L(i * 5, -1.5, i * 5, 1.5, .4) + L(-i * 5, -1.5, -i * 5, 1.5, .4); h += '<circle r=".7" fill="#e02a18" stroke="none"/>'; }
    $('ret').innerHTML = h + `<text x="0" y="86" font-size="4.6" text-anchor="middle" stroke="none" fill="#222" font-family="sans-serif">${rear ? '뒤 스코프 · ' : ''}${mag === SCOPES[id].mag ? SCOPES[id].name : mag + '배율'} · 영점 ${zero}m</text>`;
  },
  project(cam, p, el, up, keep) { const v = this._v.copy(p); v.y += up; const dz = v.clone().applyMatrix4(cam.matrixWorldInverse).z; v.project(cam); let x = v.x, y = v.y; if (dz > -.1) { if (!keep) { el.style.display = 'none'; return; } x = x > 0 ? -1 : 1; y = 0; } if (keep) { x = clamp(x, -.86, .86); y = clamp(y, -.4, .72); } el.style.display = ''; el.style.transform = `translate(${(x * .5 + .5) * innerWidth}px,${(-y * .5 + .5) * innerHeight}px) translate(-50%,-100%)`; }
};
