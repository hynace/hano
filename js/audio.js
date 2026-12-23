// 총성, 발소리, 바람까지 전부 WebAudio로 합성한다.
const Snd = {
  ctx: null, on: true, vol: .6,
  init() {
    if (this.ctx) { this.ctx.resume(); return; }
    try {
      const c = this.ctx = new (window.AudioContext || window.webkitAudioContext)(), cp = c.createDynamicsCompressor();
      this.out = c.createGain(); this.out.gain.value = this.on ? this.vol : 0; this.out.connect(cp); cp.connect(c.destination);
      const n = this.noise = c.createBuffer(1, c.sampleRate * 2, c.sampleRate), d = n.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
      const len = c.sampleRate * 1.6, ir = c.createBuffer(2, len, c.sampleRate);   // 야외 잔향
      for (let k = 0; k < 2; k++) { const q = ir.getChannelData(k); let lp = 0; for (let i = 0; i < len; i++) { const t = i / len; lp += ((Math.random() * 2 - 1) - lp) * (.5 - t * .42); q[i] = lp * Math.pow(1 - t, 3.2) * (i % 7919 < 600 ? 1.6 : 1); } }
      this.rev = c.createConvolver(); this.rev.buffer = ir; const rg = c.createGain(); rg.gain.value = .8; this.rev.connect(rg); rg.connect(this.out);
      const w = c.createBufferSource(), f = c.createBiquadFilter(), g = c.createGain(), l = c.createOscillator(), lg = c.createGain(); w.buffer = n; w.loop = true; f.type = 'bandpass'; f.frequency.value = 320; f.Q.value = .5; g.gain.value = .045; l.frequency.value = .09; lg.gain.value = .022; l.connect(lg); lg.connect(g.gain); w.connect(f); f.connect(g); g.connect(this.out); w.start(); l.start();
    } catch (e) { this.ctx = null; }
  },
  toggle() { this.on = !this.on; if (this.ctx) this.out.gain.value = this.on ? this.vol : 0; return this.on; },
  // pan -1..1, d 거리(m). 멀수록 늦고 먹먹하게
  bus(pan, d, wet) { const c = this.ctx, g = c.createGain(), p = c.createStereoPanner ? c.createStereoPanner() : c.createGain(), f = c.createBiquadFilter(); if (p.pan) p.pan.value = pan * .8; f.type = 'lowpass'; f.frequency.value = Math.max(500, 18000 / (1 + d / 28)); g.gain.value = 1 / (1 + d / 34); f.connect(g); g.connect(p); p.connect(this.out); if (wet) { const w = c.createGain(); w.gain.value = wet; f.connect(w); w.connect(this.rev); } return f; },
  nz(to, t, type, f0, f1, dur, vol, q = .7) { const c = this.ctx, s = c.createBufferSource(), f = c.createBiquadFilter(), g = c.createGain(); s.buffer = this.noise; f.type = type; f.Q.value = q; f.frequency.setValueAtTime(f0, t); f.frequency.exponentialRampToValueAtTime(f1, t + dur); g.gain.setValueAtTime(vol, t); g.gain.exponentialRampToValueAtTime(.0008, t + dur); s.connect(f); f.connect(g); g.connect(to); s.start(t, Math.random()); s.stop(t + dur); },
  osc(to, t, type, f0, f1, dur, vol) { const c = this.ctx, o = c.createOscillator(), g = c.createGain(); o.type = type; o.frequency.setValueAtTime(f0, t); o.frequency.exponentialRampToValueAtTime(f1, t + dur); g.gain.setValueAtTime(vol, t); g.gain.exponentialRampToValueAtTime(.0008, t + dur); o.connect(g); g.connect(to); o.start(t); o.stop(t + dur); },
  gun(kind, d = 0, pan = 0, hush = 0) {
    if (hush) { if (!this.ctx) return; const t = this.ctx.currentTime + d / 340, b = this.bus(pan, d * 2, .08); this.nz(b, t, 'bandpass', 1500, 420, .09, .75, .8); this.nz(b, t, 'highpass', 4200, 2600, .03, .22); this.osc(b, t, 'sine', 150, 60, .07, .35); return; }
    if (!this.ctx) return; const t = this.ctx.currentTime + d / 340, K = { ar: [5200, .13, 1, 170], ak: [3600, .17, 1.1, 125], smg: [4200, .1, .7, 210], sr: [6500, .3, 1.5, 92] }[kind], b = this.bus(pan, d, kind === 'sr' ? .55 : .26);
    this.nz(b, t, 'highpass', 2500, 1200, .025, .9 * K[2]); this.nz(b, t, 'lowpass', K[0], 260, K[1], .85 * K[2]); this.osc(b, t, 'triangle', K[3], 38, K[1] * .9, .8 * K[2]);
  },
  crack(pan) { if (!this.ctx) return; const t = this.ctx.currentTime, b = this.bus(pan, 0, .1); this.nz(b, t, 'highpass', 6000, 2500, .03, .4); this.nz(b, t + .02, 'bandpass', 3000, 900, .12, .12, 3); },
  boom(d, pan) { if (!this.ctx) return; const t = this.ctx.currentTime + d / 340, b = this.bus(pan, d * .6, .9); this.nz(b, t, 'lowpass', 2600, 60, 1.1, 1.6); this.osc(b, t, 'sine', 90, 24, .8, 1.5); },
  step(d, pan, run, wood) { if (!this.ctx || d > 42) return; const t = this.ctx.currentTime, b = this.bus(pan, d * 2.2, 0), v = run ? .26 : .13; this.nz(b, t, 'lowpass', wood ? 420 : 900, 130, .09, v * 1.5); if (!wood) this.nz(b, t + .015, 'bandpass', 3200, 1700, .09, v * .5); },
  tick(f = 3200, v = .22, delay = 0) { if (!this.ctx) return; this.nz(this.out, this.ctx.currentTime + delay, 'bandpass', f, f * .6, .035, v, 2); },
  reload(t) { this.tick(1800, .5); this.tick(2600, .4, t * .3); this.tick(1500, .6, t * .62); this.tick(3000, .5, t * .85); this.tick(2200, .5, t * .92); },
  bolt() { this.tick(2400, .5, .3); this.tick(1700, .5, .5); this.tick(2600, .5, .72); },
  swap() { this.tick(1300, .5); this.tick(2700, .4, .12); },
  spot(pan) { if (!this.ctx) return; const t = this.ctx.currentTime, b = this.bus(pan, 0, .1); this.osc(b, t, 'square', 740, 740, .07, .1); this.osc(b, t + .09, 'square', 1110, 1110, .13, .1); },
  hit(h) { if (!this.ctx) return; const t = this.ctx.currentTime; this.nz(this.out, t, 'bandpass', h ? 3400 : 1100, h ? 1800 : 500, .07, .6, 1.5); if (h) this.osc(this.out, t, 'triangle', 2300, 1500, .12, .16); },
  hurt() { if (!this.ctx) return; const t = this.ctx.currentTime; this.nz(this.out, t, 'lowpass', 900, 120, .16, .8); this.osc(this.out, t, 'sine', 120, 50, .18, .5); },
  money() { if (!this.ctx) return; const t = this.ctx.currentTime; this.osc(this.out, t + .25, 'triangle', 1180, 1180, .16, .07); this.osc(this.out, t + .33, 'triangle', 1570, 1570, .3, .07); },
  pick() { this.tick(900, .5); this.tick(1900, .25, .05); },
  flare(d, pan) { if (!this.ctx) return; const t = this.ctx.currentTime, b = this.bus(pan, d * .5, .3); this.nz(b, t, 'lowpass', 2500, 300, .12, .8); this.nz(b, t + .05, 'bandpass', 5200, 2600, 1.6, .25, 2); },
  plane() { if (!this.ctx) return; const c = this.ctx, t = c.currentTime, g = c.createGain(), f = c.createBiquadFilter(); f.type = 'lowpass'; f.frequency.value = 420; g.gain.setValueAtTime(.001, t); g.gain.linearRampToValueAtTime(.38, t + 2.6); g.gain.linearRampToValueAtTime(.001, t + 7); f.connect(g); g.connect(this.out); for (const v of [54, 55.4, 81, 108.6]) { const o = c.createOscillator(); o.type = 'sawtooth'; o.frequency.setValueAtTime(v * 1.06, t); o.frequency.linearRampToValueAtTime(v * .92, t + 7); o.connect(f); o.start(t); o.stop(t + 7); } }
};
