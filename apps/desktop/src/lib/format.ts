import type { Platform, Transfer } from "./types";

const nf = new Intl.NumberFormat("es", { maximumFractionDigits: 1 });

export function bytes(n: number): string {
  const units = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  while (n >= 1000 && i < units.length - 1) { n /= 1000; i++; }
  return `${nf.format(i < 2 ? Math.round(n) : n)} ${units[i]}`;
}

export function percent(t: Transfer): number {
  return t.size ? Math.floor((t.done / t.size) * 100) : 0;
}

export function left(t: Transfer): string {
  if (!t.rate) return "calculando";
  const s = Math.ceil((t.size - t.done) / t.rate);
  if (s < 60) return `quedan ${s} s`;
  return s < 3600 ? `quedan ${Math.ceil(s / 60)} min` : `quedan ${nf.format(s / 3600)} h`;
}

export function ago(at: number, now: number): string {
  const m = Math.floor((now - at) / 60e3);
  if (m < 1) return "ahora";
  if (m < 60) return `hace ${m} min`;
  return new Date(at).toLocaleTimeString("es", { hour: "2-digit", minute: "2-digit" });
}

export const platformName: Record<Platform, string> = {
  macos: "macOS", windows: "Windows", linux: "Linux", ios: "iOS", android: "Android", unknown: "Otro",
};

/** Cada equipo tiene su color: el de su pantalla, sus copias y sus envíos. */
const looks: [string, string][] = [
  ["#2438f0", "#7fa4ff"], ["#0a8f86", "#8fe6cf"], ["#d3264f", "#ff9fb2"],
  ["#e08a00", "#ffd76b"], ["#7a2fd0", "#d3a8ff"], ["#1f7a3d", "#b6e37c"],
];
/** Reparte por orden de llegada para que dos equipos a la vista no coincidan. */
const given = new Map<string, number>();
export function look(id: string): string {
  if (!given.has(id)) given.set(id, given.size);
  const [a, b] = looks[given.get(id)! % looks.length]!;
  return `--c:${a};--c2:${b}`;
}
