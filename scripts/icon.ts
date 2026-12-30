/**
 * Draws the logo and makes the icon of the app and the picture in the installer from it. Run it with `bun run icon` after a change.
 *
 * @remarks
 * The logo is a leaf, cut into three tiles like windows on a desktop. Light falls on one of them. Windows
 * shows it in many sizes, and each one is drawn on its own with edges on whole pixels, so small icons stay sharp.
 *
 * @packageDocumentation
 */
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { toBitmap } from "./bitmap";

/** The logo at one size, in pixels. Its width and height are the same. */
interface Drawing {
  /** The width and height of the whole picture. */
  readonly size: number;
  /** The width of each of the two columns. */
  readonly column: number;
  /** The space between tiles. */
  readonly gap: number;
  /** The height of the upper tile on the right. */
  readonly upper: number;
  /** The radius of the two round corners of the leaf. */
  readonly round: number;
  /** The radius of all other corners. */
  readonly radius: number;
}

const LEAF = "#3f7d48";
const LIGHT = "#a6d89f";
/** The side of the window in light mode, `--side` of the theme "leaf" in `themes.css`. */
const SIDE = "#f2f6f2";
const ROOT = resolve(import.meta.dirname, "..");

/** The logo for everything that isn't an icon of Windows. */
const LOGO: Drawing = { size: 48, column: 19, gap: 4, upper: 16, round: 16, radius: 2 };

/** The icon in each size that Windows asks for, from 16 pixels to 256, also on screens with scaling. */
const ICONS: readonly Drawing[] = [
  { size: 16, column: 6, gap: 2, upper: 5, round: 5, radius: 1 },
  { size: 20, column: 8, gap: 2, upper: 7, round: 7, radius: 1 },
  { size: 24, column: 10, gap: 2, upper: 8, round: 8, radius: 1 },
  { size: 32, column: 13, gap: 2, upper: 11, round: 11, radius: 1 },
  { size: 40, column: 16, gap: 4, upper: 13, round: 14, radius: 2 },
  LOGO,
  { size: 64, column: 25, gap: 6, upper: 21, round: 22, radius: 3 },
  { size: 256, column: 103, gap: 22, upper: 87, round: 88, radius: 11 },
];

/** The picture beside the first and the last page of the installer, in the size that Windows shows without scaling. */
const SIDEBAR = { width: 164, height: 314 };
/** How much larger the picture is in the file, so it stays sharp on screens with scaling. */
const SIDEBAR_SCALE = 2;

/** A tile, with the radius of each corner, clockwise from the upper left one. */
interface Tile {
  /** The left edge. */
  readonly left: number;
  /** The upper edge. */
  readonly top: number;
  /** The width. */
  readonly width: number;
  /** The height. */
  readonly height: number;
  /** The radius of each corner. */
  readonly corners: readonly [number, number, number, number];
}

/**
 * Draws a tile.
 *
 * @param tile - The tile.
 * @param colour - Its colour.
 * @returns The shape as SVG.
 */
function drawTile({ left, top, width, height, corners }: Tile, colour: string): string {
  const [a, b, c, d] = corners;
  const path = [
    `M${left + a} ${top}h${width - a - b}a${b} ${b} 0 0 1 ${b} ${b}`,
    `v${height - b - c}a${c} ${c} 0 0 1-${c} ${c}`,
    `h-${width - c - d}a${d} ${d} 0 0 1-${d}-${d}`,
    `v-${height - d - a}a${a} ${a} 0 0 1 ${a}-${a}Z`,
  ];
  return `  <path fill="${colour}" d="${path.join("")}" />\n`;
}

/**
 * Draws the shapes of the logo.
 *
 * @param drawing - The logo at one size.
 * @returns The shapes as SVG.
 */
function shapes({ size, column, gap, upper, round, radius: r }: Drawing): string {
  const height = 2 * column + gap;
  const start = (size - height) / 2;
  const right = start + column + gap;
  const lower = start + upper + gap;
  return [
    drawTile({ left: start, top: start, width: column, height, corners: [round, r, r, r] }, LEAF),
    drawTile({ left: right, top: start, width: column, height: upper, corners: [r, r, r, r] }, LIGHT),
    drawTile({ left: right, top: lower, width: column, height: height - upper - gap, corners: [r, r, round, r] }, LEAF),
  ].join("");
}

/**
 * Puts shapes into a square picture.
 *
 * @param size - The width and height of the picture.
 * @param content - The shapes as SVG.
 * @returns The picture as SVG.
 */
function picture(size: number, content: string): string {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size} ${size}">\n${content}</svg>\n`;
}

/**
 * Draws the picture in the installer, with the logo in its middle.
 *
 * @returns The picture as SVG. It is square, as Tauri only takes such pictures, and only its left part counts.
 */
function drawSidebar(): string {
  const { width, height } = SIDEBAR;
  const scale = 2;
  const [x, y] = [width, height].map((length) => (length - scale * LOGO.size) / 2);
  const logo = `<g transform="translate(${x} ${y}) scale(${scale})">\n${shapes(LOGO)}</g>\n`;
  return picture(height, `<rect width="${height}" height="${height}" fill="${SIDE}" />\n${logo}`);
}

/**
 * Turns a square picture into a PNG file.
 *
 * @param svg - The picture.
 * @param pixels - The width and height of the file.
 * @returns The content of the file.
 */
function render(svg: string, pixels: number): Buffer {
  const folder = mkdtempSync(join(tmpdir(), "dapple-icon-"));
  const source = join(folder, "icon.svg");
  writeFileSync(source, svg);
  const tauri = resolve(ROOT, "node_modules/@tauri-apps/cli/tauri.js");
  const size = pixels.toString();
  // Its warnings are about fonts of this computer, which the logo doesn't use. A failure still throws
  execFileSync(process.execPath, [tauri, "icon", source, "--output", folder, "--png", size], {
    cwd: ROOT,
    stdio: "pipe",
  });
  return readFileSync(join(folder, `${size}x${size}.png`));
}

/**
 * Puts pictures into one icon file of Windows.
 *
 * @param pictures - The size and the PNG file of each picture.
 * @returns The content of the icon file.
 */
function pack(pictures: readonly { readonly size: number; readonly png: Buffer }[]): Buffer {
  const header = Buffer.alloc(6 + 16 * pictures.length);
  // The kind of the file, 1 for icons, and the number of pictures
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(pictures.length, 4);
  let offset = header.length;
  for (const [index, { size, png }] of pictures.entries()) {
    const entry = 6 + 16 * index;
    // The size has one byte, in which 0 stands for 256
    header.writeUInt8(size % 256, entry);
    header.writeUInt8(size % 256, entry + 1);
    // One plane with 32 bits per pixel
    header.writeUInt16LE(1, entry + 4);
    header.writeUInt16LE(32, entry + 6);
    header.writeUInt32LE(png.length, entry + 8);
    header.writeUInt32LE(offset, entry + 12);
    offset += png.length;
  }
  return Buffer.concat([header, ...pictures.map(({ png }) => png)]);
}

writeFileSync(resolve(ROOT, "assets/logo.svg"), picture(LOGO.size, shapes(LOGO)));
const icon = pack(
  ICONS.map((drawing) => ({ size: drawing.size, png: render(picture(drawing.size, shapes(drawing)), drawing.size) })),
);
writeFileSync(resolve(ROOT, "src-tauri/icons/icon.ico"), icon);
const height = SIDEBAR.height * SIDEBAR_SCALE;
const sidebar = toBitmap(render(drawSidebar(), height), height, SIDEBAR.width * SIDEBAR_SCALE);
writeFileSync(resolve(ROOT, "src-tauri/installer/sidebar.bmp"), sidebar);
console.log("Drew assets/logo.svg, src-tauri/icons/icon.ico and src-tauri/installer/sidebar.bmp");
