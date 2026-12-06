const CFG = {
  paintColor: "#0284c7",
  playerSpeed: 220,
  climbSpeed: 170,
  ladderMoveMult: 0.75,
  carrySpeedMult: 0.9,
  catSpeed: 80,
  catSleepMin: 6,
  catSleepMax: 12,
  paintCoatRate: 8.5,
  paintDrainRate: 22,
  refillRate: 300,
  brushRadius: 22,
  ladderGap: 6,
  coverageTolerance: 0.04
};

const c = document.getElementById("game"),
  x = c.getContext("2d"),
  W = { x: 60, y: 40, w: 680, h: 350 },
  WIN = [
    { x: 150, y: 78, w: 92, h: 92 },
    { x: 438, y: 78, w: 92, h: 92 }
  ],
  pc = document.createElement("canvas");
pc.width = W.w;
pc.height = W.h;
const px = pc.getContext("2d"),
  inWin = (wx, wy) => WIN.some((wn) => wx >= wn.x && wx < wn.x + wn.w && wy >= wn.y && wy < wn.y + wn.h),
  tot = (() => {
    let t = 0;
    for (let wy = 0; wy < W.h; wy += 4)
      for (let wx = 0; wx < W.w; wx += 4)
        if (!inWin(wx, wy)) t++;
    return t;
  })(),
  btn = { x: 310, y: 274, w: 180, h: 46 },
  bkt = { x: W.x + W.w * 0.25, sp: 0, ang: 0, p: 0 },
  bed = { x: W.x + W.w * 0.75, w: 68 },
  randSleep = () => CFG.catSleepMin + Math.random() * (CFG.catSleepMax - CFG.catSleepMin),
  cat = { x: bed.x, f: -1, st: "s", t: randSleep(), wc: 0 },
  lad = { x: 400, w: 36, h: 310 },
  pl = { x: 150, cy: 0, f: 1, bk: 0, wc: 0, st: "f", pt: 100 },
  k = {},
  ptr = { on: 0, x: 0, y: 0 };
let go = 0, ta = 0, pa = 0, pct = 0, tm = 0, lt = performance.now(),
  vp = { s: 1, ox: 0, oy: 0 };

const fmtTime = (s) => {
  const m = Math.floor(s / 60),
    rem = (s % 60).toFixed(1).padStart(4, "0");
  return `${String(m).padStart(2, "0")}:${rem}`;
};

const fit = () => {
  const dpr = window.devicePixelRatio || 1,
    cw = window.innerWidth,
    ch = window.innerHeight;
  c.style.position = "fixed";
  c.style.inset = "0";
  c.style.width = `${cw}px`;
  c.style.height = `${ch}px`;
  c.style.display = "block";
  document.documentElement.style.overflow = "hidden";
  document.body.style.cssText = "margin:0;padding:0;overflow:hidden;background:#09090b;";
  c.width = Math.round(cw * dpr);
  c.height = Math.round(ch * dpr);
  const s = Math.min(c.width / 800, c.height / 450);
  vp = { s, ox: (c.width - 800 * s) * 0.5, oy: (c.height - 450 * s) * 0.5 };
};
fit();
addEventListener("resize", fit);

const calcPct = () => {
  const d = px.getImageData(0, 0, W.w, W.h).data,
    req = Math.max(0.01, 1 - CFG.coverageTolerance);
  let cov = 0;
  for (let wy = 0; wy < W.h; wy += 4) {
    for (let wx = 0; wx < W.w; wx += 4) {
      if (!inWin(wx, wy)) cov += d[(wy * W.w + wx) * 4 + 3] / 255;
    }
  }
  pct = Math.round((cov / (tot * req)) * 100);
};

const rst = () => {
  go = ta = pa = bkt.sp = bkt.ang = bkt.p = cat.wc = pl.cy = pl.bk = pl.wc = ptr.on = pct = tm = 0;
  px.clearRect(0, 0, W.w, W.h);
  cat.x = bed.x;
  cat.f = -1;
  cat.st = "s";
  cat.t = randSleep();
  lad.x = 400;
  pl.x = 150;
  pl.f = 1;
  pl.st = "f";
  pl.pt = 100;
};

onkeydown = (e) => {
  if (["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Space"].includes(e.code)) e.preventDefault();
  k[e.code] = 1;
  if (go && e.code === "Space") rst();
};
onkeyup = (e) => (k[e.code] = 0);

const pt = (e) => {
  const r = c.getBoundingClientRect(),
    cx = ((e.clientX - r.left) * c.width) / r.width,
    cy = ((e.clientY - r.top) * c.height) / r.height;
  return { x: (cx - vp.ox) / vp.s, y: (cy - vp.oy) / vp.s };
};

c.onpointerdown = (e) => {
  const p = pt(e);
  if (go) {
    if (p.x >= btn.x && p.x <= btn.x + btn.w && p.y >= btn.y && p.y <= btn.y + btn.h) rst();
    return;
  }
  c.setPointerCapture(e.pointerId);
  ptr.on = 1;
  ptr.x = p.x;
  ptr.y = p.y;
};
c.onpointermove = (e) => {
  if (ptr.on && !go) Object.assign(ptr, pt(e));
};
c.onpointerup = c.onpointercancel = () => (ptr.on = 0);

const bp = document.getElementById("btn-paint");
if (bp) {
  bp.onpointerdown = (e) => {
    e.preventDefault();
    if (go) return rst();
    ta = 1;
    bp.classList.add("active");
  };
  ["pointerup", "pointerleave", "pointercancel"].forEach((ev) =>
    bp.addEventListener(ev, () => {
      ta = 0;
      bp.classList.remove("active");
    })
  );
}

const upd = (dt) => {
  if (bkt.sp) {
    bkt.ang = Math.max(-Math.PI / 2, bkt.ang - 5.5 * dt);
    if (bkt.ang <= -Math.PI * 0.35) bkt.p = Math.min(1, bkt.p + 1.4 * dt);
  }
  if (go) return;
  tm += dt;
  const fy = W.y + W.h,
    act = Boolean(k.Space || ta || ptr.on),
    jp = act && !pa;
  pa = act;
  let l = k.KeyA || k.ArrowLeft,
    r = k.KeyD || k.ArrowRight,
    u = k.KeyW || k.ArrowUp,
    d = k.KeyS || k.ArrowDown;
  if (ptr.on) {
    const dx = ptr.x - pl.x,
      dy = ptr.y - (fy - pl.cy - 30);
    if (dx < -14) l = 1;
    if (dx > 14) r = 1;
    if (dy < -30) u = 1;
    if (dy > 30) d = 1;
  }
  const atLad = Math.abs(pl.x - (lad.x + lad.w / 2)) < 24,
    clkLad = ptr.on && ptr.x >= lad.x - 10 && ptr.x <= lad.x + lad.w + 10 && Math.abs(ptr.x - pl.x) <= 26;
  if (pl.st === "f" && jp && atLad && (!ptr.on || clkLad)) {
    pl.st = "g";
    pl.bk = 0;
  } else if (pl.st === "g" && !act) pl.st = "f";
  if (pl.st === "f" || pl.st === "cc") {
    pl.bk = 0;
    const s = pl.st === "cc" ? CFG.playerSpeed * CFG.carrySpeedMult : CFG.playerSpeed,
      ox = pl.x;
    if (l) { pl.x -= s * dt; pl.f = -1; }
    if (r) { pl.x += s * dt; pl.f = 1; }
    pl.x = Math.max(W.x + 15, Math.min(W.x + W.w - 15, pl.x));
    pl.wc = pl.x !== ox ? pl.wc + dt * 13 : 0;
    if (pl.st === "f" && u && pl.x > lad.x && pl.x < lad.x + lad.w) {
      pl.st = "c";
      pl.bk = 1;
      pl.wc = 0;
      pl.x = lad.x + lad.w / 2;
    }
  } else if (pl.st === "g") {
    let dx = 0;
    if (l) { dx -= CFG.playerSpeed * CFG.ladderMoveMult * dt; pl.f = -1; }
    if (r) { dx += CFG.playerSpeed * CFG.ladderMoveMult * dt; pl.f = 1; }
    const nx = Math.max(W.x, Math.min(W.x + W.w - lad.w, lad.x + dx));
    pl.wc = nx !== lad.x ? pl.wc + dt * 10 : 0;
    pl.x += nx - lad.x;
    lad.x = nx;
  } else if (pl.st === "c") {
    if (u) { pl.cy += CFG.climbSpeed * dt; pl.bk = 1; }
    if (d) { pl.cy -= CFG.climbSpeed * dt; pl.bk = 1; }
    if (l) { pl.x -= 95 * dt; pl.f = -1; pl.bk = 0; }
    if (r) { pl.x += 95 * dt; pl.f = 1; pl.bk = 0; }
    pl.x = Math.max(lad.x - 4, Math.min(lad.x + lad.w + 4, pl.x));
    pl.cy = Math.max(0, Math.min(lad.h - 5, pl.cy));
    if (!pl.cy && d) { pl.st = "f"; pl.bk = 0; }
  }
  if (cat.st === "s") {
    cat.x = bed.x;
    if ((cat.t -= dt) <= 0 && !bkt.sp) { cat.st = "w"; cat.f = -1; }
  } else if (cat.st === "w") {
    cat.x -= CFG.catSpeed * dt;
    cat.wc += dt * 12;
    if (pl.st === "f" && Math.abs(pl.x - cat.x) < 34) {
      cat.st = "cd";
      pl.st = "cc";
    } else if (cat.x <= bkt.x + 20) {
      cat.x = bkt.x + 20;
      bkt.sp = go = 1;
      ptr.on = ta = 0;
    }
  } else if (cat.st === "cd") {
    cat.x = pl.x;
    cat.f = pl.f;
    if (pl.st === "cc" && Math.abs(pl.x - bed.x) < 38) {
      cat.x = bed.x;
      cat.st = "s";
      cat.f = -1;
      cat.t = randSleep();
      pl.st = "f";
    }
  }
  if (!bkt.sp && pl.st === "f" && Math.abs(pl.x - bkt.x) < 38 && pl.pt < 100) {
    pl.pt = Math.min(100, pl.pt + CFG.refillRate * dt);
  }
  if (act && (pl.st === "f" || pl.st === "c") && pl.pt > 0) {
    const r = CFG.brushRadius,
      og = pl.st === "f",
      bx = Math.max(0, Math.min(W.w, pl.x + pl.f * 20 - W.x)),
      by = Math.max(0, Math.min(W.h, W.h - (og ? 56 : 48) - pl.cy)),
      bl = lad.x - W.x + CFG.ladderGap,
      br = lad.x + lad.w - W.x - CFG.ladderGap,
      ltp = Math.max(0, W.h + 6 - lad.h),
      x0 = Math.max(0, Math.floor(bx - r)),
      x1 = Math.min(W.w - 1, Math.ceil(bx + r)),
      y0 = Math.max(0, Math.floor(by - r)),
      y1 = Math.min(W.h - 1, og ? W.h - 1 : Math.ceil(by + r)),
      w = x1 - x0 + 1,
      h = y1 - y0 + 1;
    if (w > 0 && h > 0) {
      const a = Math.min(0.6, dt * CFG.paintCoatRate),
        before = px.getImageData(x0, y0, w, h).data;
      px.save();
      px.beginPath();
      px.rect(0, 0, Math.max(0, bl), W.h);
      px.rect(Math.min(W.w, br), 0, Math.max(0, W.w - br), W.h);
      if (ltp > 0) px.rect(bl, 0, br - bl, ltp);
      px.clip();
      px.globalAlpha = a;
      px.fillStyle = CFG.paintColor;
      px.fillRect(bx - r, by - r, r * 2, og ? W.h - (by - r) : r * 2);
      px.globalCompositeOperation = "destination-out";
      px.globalAlpha = 1;
      WIN.forEach((wn) => px.fillRect(wn.x, wn.y, wn.w, wn.h));
      px.restore();
      const after = px.getImageData(x0, y0, w, h).data;
      let changed = 0;
      for (let i = 3; i < after.length; i += 4) {
        if (after[i] > before[i]) { changed = 1; break; }
      }
      if (changed) {
        pl.pt = Math.max(0, pl.pt - CFG.paintDrainRate * dt);
        calcPct();
      }
    }
  }
};

const drwEnv = (fy, by) => {
  x.fillStyle = "#e4e4e7";
  x.fillRect(W.x, W.y, W.w, W.h);
  x.drawImage(pc, W.x, W.y);
  WIN.forEach((wn, idx) => {
    const wx = W.x + wn.x, wy = W.y + wn.y, hz = wy + wn.h * 0.72;
    x.save();
    x.beginPath();
    x.rect(wx, wy, wn.w, wn.h);
    x.clip();
    const sky = x.createLinearGradient(0, wy, 0, hz);
    sky.addColorStop(0, "#38bdf8");
    sky.addColorStop(1, "#bae6fd");
    x.fillStyle = sky;
    x.fillRect(wx, wy, wn.w, wn.h);
    x.fillStyle = "#fef08a";
    x.beginPath();
    x.arc(wx + (idx ? 18 : 74), wy + 18, 6.5, 0, Math.PI * 2);
    x.fill();
    x.fillStyle = "#eab308";
    x.fillRect(wx, hz, wn.w, wn.h - (hz - wy));
    const pyr = (cx, baseY, halfW, h, cap) => {
      x.fillStyle = "#d97706";
      x.beginPath();
      x.moveTo(cx, baseY - h);
      x.lineTo(cx - halfW, baseY);
      x.lineTo(cx + 2, baseY);
      x.closePath();
      x.fill();
      x.fillStyle = "#f59e0b";
      x.beginPath();
      x.moveTo(cx, baseY - h);
      x.lineTo(cx + 2, baseY);
      x.lineTo(cx + halfW, baseY);
      x.closePath();
      x.fill();
      if (cap) {
        x.fillStyle = "#fef3c7";
        x.beginPath();
        x.moveTo(cx, baseY - h);
        x.lineTo(cx - halfW * 0.28, baseY - h * 0.72);
        x.lineTo(cx + halfW * 0.28, baseY - h * 0.72);
        x.closePath();
        x.fill();
      }
    };
    if (idx === 0) {
      pyr(wx + 28, hz + 1, 25, 36, 1);
      pyr(wx + 66, hz + 2, 29, 44, 0);
    } else {
      pyr(wx + 25, hz + 1, 19, 25, 0);
      pyr(wx + 9, hz + 2, 6, 7, 0);
      pyr(wx + 18, hz + 2, 6, 7, 0);
      const sx = wx + 62, sy = hz + 13;
      x.fillStyle = "#b45309";
      x.fillRect(sx - 16, sy - 8, 22, 8);
      x.fillRect(sx + 4, sy - 3, 12, 3);
      x.beginPath();
      x.arc(sx - 15, sy - 4, 4, 0, Math.PI * 2);
      x.fill();
      x.fillStyle = "#92400e";
      x.beginPath();
      x.moveTo(sx + 3, sy - 16);
      x.lineTo(sx - 1, sy - 7);
      x.lineTo(sx + 9, sy - 7);
      x.closePath();
      x.fill();
      x.fillStyle = "#d97706";
      x.beginPath();
      x.arc(sx + 6, sy - 12, 3.5, 0, Math.PI * 2);
      x.fill();
    }
    x.restore();
    x.strokeStyle = "#78350f";
    x.lineWidth = 3.5;
    x.strokeRect(wx, wy, wn.w, wn.h);
    x.lineWidth = 1.5;
    x.beginPath();
    x.moveTo(wx + wn.w / 2, wy);
    x.lineTo(wx + wn.w / 2, wy + wn.h);
    x.moveTo(wx, wy + wn.h / 2);
    x.lineTo(wx + wn.w, wy + wn.h / 2);
    x.stroke();
    x.fillStyle = "#92400e";
    x.fillRect(wx - 4, wy + wn.h, wn.w + 8, 5);
  });
  const hw = bed.w / 2;
  x.fillStyle = "#52525b";
  x.fillRect(W.x, fy, W.w, 45);
  x.strokeStyle = "#3f3f46";
  x.beginPath();
  x.moveTo(W.x, fy);
  x.lineTo(W.x + W.w, fy);
  x.stroke();
  x.fillStyle = "rgba(0,0,0,0.3)";
  x.beginPath();
  x.ellipse(bed.x, by, hw + 2, 5, 0, 0, Math.PI * 2);
  x.fill();
  x.fillStyle = "#b91c1c";
  x.beginPath();
  x.ellipse(bed.x, by - 7, hw, 10, 0, 0, Math.PI * 2);
  x.fill();
  x.strokeStyle = "#eab308";
  x.lineWidth = 1.5;
  x.beginPath();
  x.ellipse(bed.x, by - 7, hw, 10, 0, 0, Math.PI * 2);
  x.stroke();
  x.fillStyle = "#7f1d1d";
  x.beginPath();
  x.ellipse(bed.x, by - 8, hw - 8, 6, 0, 0, Math.PI * 2);
  x.fill();
  x.fillStyle = "#eab308";
  x.beginPath();
  x.arc(bed.x - hw - 2, by - 4, 2.5, 0, Math.PI * 2);
  x.arc(bed.x + hw + 2, by - 4, 2.5, 0, Math.PI * 2);
  x.fill();
  if (cat.st === "s") {
    const cx = bed.x - 3, cy = by - 10, t = performance.now() / 700,
      z1 = cy - 11 - (t % 1) * 8, z2 = cy - 18 - ((t + 0.5) % 1) * 8;
    x.strokeStyle = "#18181b";
    x.lineWidth = 3.5;
    x.beginPath();
    x.arc(cx - 4, cy, 8, Math.PI * 0.2, Math.PI * 1.15);
    x.stroke();
    x.fillStyle = "#18181b";
    x.beginPath();
    x.ellipse(cx, cy, 11, 6.5, 0, 0, Math.PI * 2);
    x.arc(cx + 9, cy - 2, 5.5, 0, Math.PI * 2);
    x.fill();
    x.beginPath();
    x.moveTo(cx + 5, cy - 6); x.lineTo(cx + 6, cy - 12); x.lineTo(cx + 10, cy - 7);
    x.moveTo(cx + 10, cy - 7); x.lineTo(cx + 13, cy - 12); x.lineTo(cx + 14, cy - 6);
    x.fill();
    x.fillStyle = "#eab308";
    x.fillRect(cx + 4, cy - 1, 3, 4.5);
    x.strokeStyle = "#facc15";
    x.lineWidth = 1.2;
    x.beginPath();
    x.arc(cx + 10, cy - 2, 2, 0.1 * Math.PI, 0.9 * Math.PI);
    x.stroke();
    x.font = "bold 12px system-ui,sans-serif";
    x.lineJoin = "round";
    x.strokeStyle = "#000";
    x.lineWidth = 2.5;
    x.strokeText("z", cx + 15, z1);
    x.strokeText("Z", cx + 22, z2);
    x.fillStyle = "#fff";
    x.fillText("z", cx + 15, z1);
    x.fillText("Z", cx + 22, z2);
  }
  const lift = pl.st === "g" ? 10 : 0,
    lb = fy + 6 - lift,
    ltp = lb - lad.h;
  x.strokeStyle = "#d97706";
  x.lineWidth = 3.5;
  x.beginPath();
  x.moveTo(lad.x, lb); x.lineTo(lad.x, ltp);
  x.moveTo(lad.x + lad.w, lb); x.lineTo(lad.x + lad.w, ltp);
  x.stroke();
  x.lineWidth = 2;
  for (let y = lb - 22; y > ltp; y -= 24) {
    x.beginPath();
    x.moveTo(lad.x, y); x.lineTo(lad.x + lad.w, y);
    x.stroke();
  }
  if (bkt.p > 0) {
    const pw = 68 * bkt.p;
    x.fillStyle = CFG.paintColor;
    x.beginPath();
    x.ellipse(bkt.x - 24 - pw * 0.5, by + 1, pw * 0.55, 5.5 * bkt.p, 0, 0, Math.PI * 2);
    x.fill();
  }
  x.save();
  x.translate(bkt.x - 14, by);
  x.rotate(bkt.ang);
  const bg = x.createLinearGradient(0, 0, 28, 0);
  bg.addColorStop(0, "#52525b");
  bg.addColorStop(0.45, "#a1a1aa");
  bg.addColorStop(1, "#52525b");
  x.fillStyle = bg;
  x.beginPath();
  x.moveTo(0, -22);
  x.lineTo(2, -2);
  x.ellipse(14, -2, 12, 4, 0, Math.PI, 0, true);
  x.lineTo(28, -22);
  x.closePath();
  x.fill();
  x.strokeStyle = "#3f3f46";
  x.lineWidth = 1.4;
  x.stroke();
  x.fillStyle = "#3f3f46";
  x.beginPath();
  x.ellipse(14, -22, 14, 4.5, 0, 0, Math.PI * 2);
  x.fill();
  if (!bkt.sp || bkt.p < 0.6) {
    x.fillStyle = CFG.paintColor;
    x.beginPath();
    x.ellipse(14, -21.5, 11.5, 3.3, 0, 0, Math.PI * 2);
    x.fill();
  }
  x.strokeStyle = "#d4d4d8";
  x.lineWidth = 1.5;
  x.beginPath();
  x.ellipse(14, -22, 14, 4.5, 0, 0, Math.PI * 2);
  x.stroke();
  x.strokeStyle = "#a1a1aa";
  x.beginPath();
  x.arc(14, -20, 14, Math.PI * 0.08, Math.PI * 0.92);
  x.stroke();
  x.restore();
  if (cat.st === "w") {
    const s = Math.sin(cat.wc) * 3;
    x.save();
    x.translate(cat.x, by);
    x.scale(cat.f, 1);
    x.fillStyle = "rgba(0,0,0,0.3)";
    x.beginPath();
    x.ellipse(0, 0, 14, 4, 0, 0, Math.PI * 2);
    x.fill();
    x.fillStyle = "#18181b";
    x.fillRect(-9 + s, -8, 3, 8); x.fillRect(-4 - s, -8, 3, 8);
    x.fillRect(4 + s, -8, 3, 8); x.fillRect(8 - s, -8, 3, 8);
    x.strokeStyle = "#18181b";
    x.lineWidth = 3;
    x.beginPath();
    x.moveTo(-10, -12); x.quadraticCurveTo(-17, -22, -13, -27);
    x.stroke();
    x.beginPath();
    x.ellipse(0, -11, 11, 5.5, 0, 0, Math.PI * 2);
    x.arc(11, -15, 5.5, 0, Math.PI * 2);
    x.fill();
    x.beginPath();
    x.moveTo(8, -19); x.lineTo(9, -25); x.lineTo(12, -20);
    x.moveTo(12, -20); x.lineTo(14, -25); x.lineTo(16, -19);
    x.fill();
    x.fillStyle = "#eab308";
    x.fillRect(6, -15, 3, 7);
    x.fillStyle = "#facc15";
    x.beginPath();
    x.arc(13, -16, 1.5, 0, Math.PI * 2);
    x.fill();
    x.restore();
  }
};

const drwPl = (py) => {
  if (!pl.cy) {
    x.fillStyle = "rgba(0,0,0,0.35)";
    x.beginPath();
    x.ellipse(pl.x, py, 16, 6, 0, 0, Math.PI * 2);
    x.fill();
  }
  if (pl.st === "c" && pl.bk) {
    const cs = Math.sin(pl.cy * 0.14) * 3,
      lx = lad.x - pl.x,
      rx = lad.x + lad.w - pl.x,
      ptg = Boolean(k.Space || ta || ptr.on) && pl.pt > 0;
    x.save();
    x.translate(pl.x, py);
    x.fillStyle = "#18181b";
    x.fillRect(-9, -22 - cs, 6, 20);
    x.fillRect(3, -22 + cs, 6, 20);
    x.fillStyle = "#f4f4f5";
    x.fillRect(-12, -34, 24, 15);
    x.fillStyle = "#eab308";
    x.fillRect(-12, -35, 24, 4);
    x.fillStyle = "#18181b";
    x.fillRect(-12, -56, 24, 21);
    x.fillStyle = "#eab308";
    x.beginPath();
    x.arc(0, -56, 12, 0, Math.PI);
    x.fill();
    x.strokeStyle = "#18181b";
    x.lineWidth = 4.5;
    x.beginPath();
    x.moveTo(-11, -52);
    x.lineTo(lx, -56 + cs);
    x.moveTo(11, -52);
    x.lineTo(ptg ? pl.f * 18 : rx, ptg ? -49 : -56 - cs);
    x.stroke();
    x.fillStyle = "#18181b";
    x.beginPath();
    x.arc(lx, -56 + cs, 3.2, 0, Math.PI * 2);
    if (!ptg) x.arc(rx, -56 - cs, 3.2, 0, Math.PI * 2);
    x.fill();
    const hx = ptg ? pl.f * 18 : rx,
      hy = ptg ? -49 : -56 - cs;
    x.save();
    x.translate(hx, hy);
    if (ptg && pl.f < 0) x.scale(-1, 1);
    x.strokeStyle = "#09090b";
    x.lineWidth = 1.5;
    x.fillStyle = "#451a03";
    x.fillRect(-2, -3, 11, 5);
    x.strokeRect(-2, -3, 11, 5);
    x.fillStyle = "#71717a";
    x.fillRect(9, -3.5, 4, 6);
    x.fillStyle = pl.pt > 0 ? CFG.paintColor : "#3f3f46";
    x.fillRect(13, -5, 8, 9);
    x.strokeRect(13, -5, 8, 9);
    x.restore();
    x.fillStyle = "#18181b";
    x.beginPath();
    x.moveTo(-8, -68); x.lineTo(-10, -92); x.lineTo(-2, -70);
    x.moveTo(8, -68); x.lineTo(10, -92); x.lineTo(2, -70);
    x.fill();
    x.fillStyle = "#ca8a04";
    x.beginPath();
    x.moveTo(-6, -70); x.lineTo(-8, -86); x.lineTo(-4, -71);
    x.moveTo(6, -70); x.lineTo(8, -86); x.lineTo(4, -71);
    x.fill();
    x.fillStyle = "#18181b";
    x.beginPath();
    x.arc(0, -64, 9.5, 0, Math.PI * 2);
    x.fill();
    x.fillStyle = "#eab308";
    x.fillRect(-9, -63, 4, 13);
    x.fillRect(5, -63, 4, 13);
    x.restore();
    return;
  }
  const wlk = pl.st !== "c" && pl.wc > 0,
    sw = wlk ? Math.sin(pl.wc) * 0.45 : 0,
    bob = wlk ? Math.abs(Math.sin(pl.wc)) * -2.2 : 0;
  x.save();
  x.translate(pl.x, py);
  x.scale(pl.f, 1);
  x.fillStyle = "#18181b";
  if (pl.st === "c") {
    const anch = Math.max(-14, Math.min(2, ((pl.f > 0 ? lad.x + 8 : lad.x + lad.w - 8) - pl.x) * pl.f));
    x.strokeStyle = "#18181b";
    x.lineWidth = 6;
    x.beginPath();
    x.moveTo(-4, -22);
    x.lineTo(anch, 0);
    x.stroke();
    x.fillRect(2, -22, 6, 22);
  } else {
    x.save();
    x.translate(-5, -22 + bob);
    x.rotate(-sw);
    x.fillRect(-3, 0, 6, 22);
    x.restore();
    x.save();
    x.translate(5, -22 + bob);
    x.rotate(sw);
    x.fillRect(-3, 0, 6, 22);
    x.restore();
  }
  x.translate(0, bob);
  x.fillStyle = "#f4f4f5";
  x.fillRect(-11, -34, 22, 16);
  x.fillStyle = "#eab308";
  x.fillRect(-11, -35, 22, 4);
  x.fillStyle = "#18181b";
  x.fillRect(-11, -56, 22, 21);
  x.fillStyle = "#eab308";
  x.beginPath();
  x.arc(0, -55, 11, 0, Math.PI);
  x.fill();
  x.fillStyle = "#18181b";
  x.beginPath();
  x.moveTo(-7, -68); x.lineTo(-9, -92); x.lineTo(-1, -70);
  x.moveTo(0, -70); x.lineTo(3, -92); x.lineTo(7, -68);
  x.fill();
  x.fillStyle = "#ca8a04";
  x.beginPath();
  x.moveTo(1, -71); x.lineTo(3, -86); x.lineTo(5, -70);
  x.fill();
  x.fillStyle = "#18181b";
  x.beginPath();
  x.arc(0, -64, 9, 0, Math.PI * 2);
  x.fill();
  x.fillRect(3, -67, 13, 7);
  x.fillStyle = "#eab308";
  x.fillRect(-9, -66, 5, 14);
  x.fillStyle = "#facc15";
  x.beginPath();
  x.arc(3, -66, 2, 0, Math.PI * 2);
  x.fill();
  if (pl.st === "cc") {
    x.fillStyle = "#18181b";
    x.beginPath();
    x.ellipse(10, -40, 10, 5.5, 0, 0, Math.PI * 2);
    x.arc(19, -43, 5, 0, Math.PI * 2);
    x.fill();
    x.fillRect(5, -36, 3, 6);
    x.fillRect(12, -36, 3, 6);
    x.strokeStyle = "#18181b";
    x.lineWidth = 2.5;
    x.beginPath();
    x.moveTo(1, -40); x.quadraticCurveTo(-5, -34, -3, -29);
    x.stroke();
    x.beginPath();
    x.moveTo(16, -47); x.lineTo(17, -52); x.lineTo(20, -48);
    x.moveTo(20, -48); x.lineTo(22, -52); x.lineTo(23, -47);
    x.fill();
    x.fillStyle = "#eab308";
    x.fillRect(14, -43, 2.5, 6);
    x.fillStyle = "#facc15";
    x.beginPath();
    x.arc(21, -44, 1.4, 0, Math.PI * 2);
    x.fill();
  } else {
    x.strokeStyle = "#09090b";
    x.lineWidth = 1.5;
    x.fillStyle = "#451a03";
    x.fillRect(8, -51, 12, 6);
    x.strokeRect(8, -51, 12, 6);
    x.fillStyle = "#71717a";
    x.fillRect(20, -52, 4, 8);
    x.fillStyle = pl.pt > 0 ? CFG.paintColor : "#3f3f46";
    x.fillRect(24, -54, 9, 12);
    x.strokeRect(24, -54, 9, 12);
  }
  x.restore();
};

const drwUi = () => {
  if (ptr.on && !go) {
    x.strokeStyle = "rgba(56,189,248,0.5)";
    x.lineWidth = 2;
    x.beginPath();
    x.arc(ptr.x, ptr.y, 12, 0, Math.PI * 2);
    x.stroke();
  }
  x.fillStyle = "#fff";
  x.font = "bold 16px system-ui,sans-serif";
  x.fillText(`Wall Painted: ${pct}%`, 20, 26);
  x.fillText(`Time: ${fmtTime(tm)}`, 175, 26);
  x.fillText("Brush Paint:", 305, 26);
  x.strokeStyle = "#fff";
  x.lineWidth = 2;
  x.strokeRect(405, 12, 140, 16);
  x.fillStyle = pl.pt > 20 ? CFG.paintColor : "#ef4444";
  x.fillRect(407, 14, pl.pt * 1.36, 12);
  if (go) {
    x.fillStyle = "rgba(9,9,11,0.78)";
    x.fillRect(0, 0, 800, 450);
    x.textAlign = "center";
    x.fillStyle = "#ef4444";
    x.font = "bold 52px system-ui,sans-serif";
    x.fillText("GAME OVER", 400, 214);
    x.fillStyle = "#e4e4e7";
    x.font = "18px system-ui,sans-serif";
    x.fillText(`The cat knocked over your paint bucket! (${fmtTime(tm)})`, 400, 248);
    x.fillStyle = CFG.paintColor;
    x.fillRect(btn.x, btn.y, btn.w, btn.h);
    x.strokeStyle = "#38bdf8";
    x.lineWidth = 2.5;
    x.strokeRect(btn.x, btn.y, btn.w, btn.h);
    x.fillStyle = "#fff";
    x.font = "bold 18px system-ui,sans-serif";
    x.fillText("Try Again", 400, btn.y + 29);
    x.textAlign = "left";
  }
};

const drw = () => {
  x.setTransform(1, 0, 0, 1, 0, 0);
  x.fillStyle = "#09090b";
  x.fillRect(0, 0, c.width, c.height);
  x.setTransform(vp.s, 0, 0, vp.s, vp.ox, vp.oy);
  const fy = W.y + W.h, by = fy + 12;
  drwEnv(fy, by);
  drwPl(by - pl.cy);
  drwUi();
};

const loop = (now) => {
  upd(Math.min(0.05, (now - lt) / 1000));
  lt = now;
  drw();
  requestAnimationFrame(loop);
};

requestAnimationFrame(loop);
