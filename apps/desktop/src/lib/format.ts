import type { Platform, Transfer, Via } from "./types";

const nf = new Intl.NumberFormat("es", { maximumFractionDigits: 1 });

export function bytes(n: number): string {
  const units = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  while (n >= 1000 && i < units.length - 1) { n /= 1000; i++; }
  return `${nf.format(i < 2 ? Math.round(n) : n)} ${units[i]}`;
}

/** «112 MB/s», «8,4 MB/s»: con los decimales justos para que no baile. */
export function speed(n: number): string {
  const units = ["B/s", "KB/s", "MB/s", "GB/s"];
  let i = 0;
  while (n >= 1000 && i < units.length - 1) { n /= 1000; i++; }
  return `${nf.format(n < 10 && i > 1 ? n : Math.round(n))} ${units[i]}`;
}

export function percent(t: Transfer): number {
  return t.size ? Math.floor((t.done / t.size) * 100) : 0;
}

export function left(t: Transfer): string {
  if (!t.rate) return "";
  const s = Math.ceil((t.size - t.done) / t.rate);
  if (s < 60) return `${s} s`;
  return s < 3600 ? `${Math.ceil(s / 60)} min` : `${nf.format(s / 3600)} h`;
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

export const viaName: Record<Via, string> = { tailscale: "Por Tailscale", vpn: "Por VPN", internet: "Por internet" };

export const extension = (name: string) => /\.([a-z0-9]{1,5})$/i.exec(name)?.[1]?.toLowerCase() ?? "";
export const live = (t: Transfer) => t.state === "active" || t.state === "waiting";

/** «Torre», «Torre y Pixel», «Torre, Pixel y 3 más». */
export function names(list: string[]) {
  const [a, b, ...rest] = list;
  if (!b) return a ?? "";
  if (rest.length === 0) return `${a} y ${b}`;
  return rest.length === 1 ? `${a}, ${b} y ${rest[0]}` : `${a}, ${b} y ${rest.length} más`;
}
