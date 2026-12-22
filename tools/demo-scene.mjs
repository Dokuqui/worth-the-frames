// Renders the synthetic scenes of the demo pack.
//
// The scenes are flat 2D "city blocks" with a sky, a ground, buildings and three togglable
// effects. They are not a real game. They exist so the loader and the voting flow can be tried
// with real files that have a known difference:
//
//   shadows            high: hard-edged shadows       ultra: soft shadows with contact darkening
//   reflections        high: none                     ultra: faded mirror image on the ground
//   texture_filtering  high: baseline                 ultra: +1 on about 1% of pixels (invisible)
//
// Only integer hashing and basic arithmetic are used, with no trigonometry, so the pixels are
// identical on every machine.

export const WIDTH = 960;
export const HEIGHT = 540;
const HORIZON = 290;

/** The settings of the demo pack, in the order they appear in the manifest. */
export const SETTINGS = ["shadows", "reflections", "texture_filtering"];
export const SCENES = ["alley", "plaza"];
export const LEVELS = ["high", "ultra"];

const BUILDINGS = {
  alley: [
    { x0: 330, x1: 620, base: 330, h: 160, color: [150, 140, 128], seed: 3 },
    { x0: 0, x1: 250, base: 470, h: 420, color: [128, 112, 104], seed: 1 },
    { x0: 700, x1: 960, base: 470, h: 380, color: [112, 120, 134], seed: 2 },
  ],
  plaza: [
    { x0: 400, x1: 520, base: 360, h: 300, color: [140, 146, 158], seed: 4 },
    { x0: 80, x1: 300, base: 430, h: 170, color: [150, 124, 108], seed: 5 },
    { x0: 620, x1: 860, base: 420, h: 120, color: [118, 132, 112], seed: 6 },
    { x0: 330, x1: 390, base: 470, h: 70, color: [160, 150, 120], seed: 7 },
  ],
};

function hash(a, b, c) {
  let h = Math.imul(a + 0x9e3779b9, 0x85ebca6b) ^ Math.imul(b + 0x7f4a7c15, 0xc2b2ae35);
  h ^= Math.imul(c + 0x165667b1, 0x27d4eb2f);
  h ^= h >>> 15;
  h = Math.imul(h, 0x2c1b3c6d);
  h ^= h >>> 12;
  h = Math.imul(h, 0x297a2d39);
  h ^= h >>> 15;
  return h >>> 0;
}

function clamp(value, low, high) {
  return Math.min(high, Math.max(low, value));
}

function smoothstep(low, high, value) {
  const t = clamp((value - low) / (high - low), 0, 1);
  return t * t * (3 - 2 * t);
}

function mix(a, b, t) {
  return a + (b - a) * t;
}

/** The colour of a building's wall at a pixel, or null when the pixel is outside the building. */
function buildingPixel(building, x, y) {
  const top = building.base - building.h;
  if (x < building.x0 || x >= building.x1 || y < top || y >= building.base) {
    return null;
  }
  const lx = x - building.x0;
  const ly = y - top;
  const shade = 0.82 + 0.18 * (ly / building.h);

  const inWindow = lx % 32 >= 6 && lx % 32 < 26 && ly % 40 >= 8 && ly % 40 < 30;
  if (inWindow) {
    const lit = hash(Math.floor(lx / 32), Math.floor(ly / 40), building.seed) % 4 === 0;
    return lit ? [238, 206, 128] : [58, 78, 98];
  }
  const edge = lx < 3 || lx >= building.x1 - building.x0 - 3 ? 0.9 : 1;
  return building.color.map((channel) => channel * shade * edge);
}

/** A shadow on the ground, as a convex quad with inward-pointing edge normals. */
function shadowQuad(building) {
  const length = building.h * 0.45;
  const depth = building.h * 0.1;
  const points = [
    [building.x0, building.base],
    [building.x1, building.base],
    [building.x1 + length, building.base + depth],
    [building.x0 + length, building.base + depth],
  ];
  let area = 0;
  for (let i = 0; i < points.length; i += 1) {
    const [ax, ay] = points[i];
    const [bx, by] = points[(i + 1) % points.length];
    area += ax * by - bx * ay;
  }
  const edges = points.map(([ax, ay], i) => {
    const [bx, by] = points[(i + 1) % points.length];
    const dx = bx - ax;
    const dy = by - ay;
    const norm = Math.sqrt(dx * dx + dy * dy);
    // For a counter-clockwise polygon (positive area) the inward normal is (-dy, dx).
    const sign = area > 0 ? 1 : -1;
    return { ax, ay, nx: (sign * -dy) / norm, ny: (sign * dx) / norm };
  });
  return { edges, building };
}

/** Distance inside the quad: positive inside, negative outside. */
function insideDistance(quad, x, y) {
  let distance = Number.POSITIVE_INFINITY;
  for (const edge of quad.edges) {
    distance = Math.min(distance, (x - edge.ax) * edge.nx + (y - edge.ay) * edge.ny);
  }
  return distance;
}

function setPixel(rgb, x, y, color) {
  const i = (y * WIDTH + x) * 3;
  rgb[i] = clamp(Math.round(color[0]), 0, 255);
  rgb[i + 1] = clamp(Math.round(color[1]), 0, 255);
  rgb[i + 2] = clamp(Math.round(color[2]), 0, 255);
}

function getPixel(rgb, x, y) {
  const i = (y * WIDTH + x) * 3;
  return [rgb[i], rgb[i + 1], rgb[i + 2]];
}

/**
 * Renders one scene with one level per setting.
 *
 * @param {"alley" | "plaza"} scene
 * @param {{ shadows: string, reflections: string, texture_filtering: string }} levels
 * @returns {Uint8Array} `WIDTH * HEIGHT * 3` bytes of RGB
 */
export function renderScene(scene, levels) {
  const buildings = [...BUILDINGS[scene]].sort((a, b) => a.base - b.base);
  const quads = buildings.map(shadowQuad);
  const rgb = new Uint8Array(WIDTH * HEIGHT * 3);

  // Sky and ground.
  for (let y = 0; y < HEIGHT; y += 1) {
    for (let x = 0; x < WIDTH; x += 1) {
      if (y < HORIZON) {
        const t = y / HORIZON;
        setPixel(rgb, x, y, [mix(64, 196, t), mix(104, 218, t), mix(168, 236, t)]);
      } else {
        const t = (y - HORIZON) / (HEIGHT - HORIZON);
        const band = (y - HORIZON) % 24 < 2 ? 0.94 : 1;
        const level = (1 - 0.12 * t) * band;
        setPixel(rgb, x, y, [86 * level, 84 * level, 80 * level]);
      }
    }
  }

  // Shadows on the ground.
  const soft = levels.shadows === "ultra";
  for (let y = HORIZON; y < HEIGHT; y += 1) {
    for (let x = 0; x < WIDTH; x += 1) {
      let darkness = 0;
      for (const quad of quads) {
        const distance = insideDistance(quad, x, y);
        if (distance < -12) continue;
        let coverage = soft ? smoothstep(-10, 10, distance) : distance >= 0 ? 1 : 0;
        if (soft) {
          const { building } = quad;
          const nearBase = clamp(1 - (y - building.base) / 36, 0, 1);
          const overBuilding = x >= building.x0 - 6 && x < building.x1 + 6 ? 1 : 0;
          coverage = Math.min(
            1,
            coverage + 0.35 * nearBase * overBuilding * (distance > -12 ? 1 : 0),
          );
        }
        darkness = Math.max(darkness, coverage);
      }
      if (darkness > 0) {
        const [r, g, b] = getPixel(rgb, x, y);
        const keep = 1 - 0.5 * darkness;
        setPixel(rgb, x, y, [r * keep, g * keep, b * keep * 1.02]);
      }
    }
  }

  // Reflections of the buildings on the ground.
  if (levels.reflections === "ultra") {
    for (const building of buildings) {
      const reach = Math.floor(building.h * 0.5);
      for (let y = building.base; y < Math.min(HEIGHT, building.base + reach); y += 1) {
        const t = (y - building.base) / reach;
        const alpha = 0.55 * (1 - t) * (1 - t);
        const mirrored = 2 * building.base - y - 1;
        for (let x = building.x0; x < building.x1; x += 1) {
          const wall = buildingPixel(building, x, mirrored);
          if (!wall) continue;
          const [r, g, b] = getPixel(rgb, x, y);
          setPixel(rgb, x, y, [
            mix(r, wall[0], alpha),
            mix(g, wall[1], alpha),
            mix(b, wall[2], alpha),
          ]);
        }
      }
    }
  }

  // Buildings, far to near.
  for (const building of buildings) {
    for (let y = building.base - building.h; y < building.base; y += 1) {
      for (let x = building.x0; x < building.x1; x += 1) {
        const wall = buildingPixel(building, x, y);
        if (wall) setPixel(rgb, x, y, wall);
      }
    }
  }

  // A difference that nobody can see: one level on about one pixel in a hundred.
  if (levels.texture_filtering === "ultra") {
    for (let y = 0; y < HEIGHT; y += 1) {
      for (let x = 0; x < WIDTH; x += 1) {
        if (hash(x, y, 99) % 97 === 0) {
          const i = (y * WIDTH + x) * 3;
          rgb[i] = Math.min(255, rgb[i] + 1);
          rgb[i + 1] = Math.min(255, rgb[i + 1] + 1);
          rgb[i + 2] = Math.min(255, rgb[i + 2] + 1);
        }
      }
    }
  }

  return rgb;
}

/** Levels of every setting at the baseline, with one setting changed. */
export function levelsFor(setting, level) {
  const levels = { shadows: "high", reflections: "high", texture_filtering: "high" };
  levels[setting] = level;
  return levels;
}
