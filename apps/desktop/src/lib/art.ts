import info from "../art/art.json";
import type { Form, Platform } from "./types";

const files = import.meta.glob<string>("../art/*.webp", { eager: true, query: "?url", import: "default" });
export const picture = (name: string) => files[`../art/${name}.webp`]!;

export type ArtName = keyof typeof info;
type Box = [number, number, number, number];
/** Todo en % de la imagen: el cuerpo del aparato, sin la sombra, y el hueco de la pantalla. */
export const art = info as unknown as Record<ArtName, { ratio: number; body: Box; screen?: Box }>;

/** Esquinas de la pantalla, algo menores que las del hueco: no deben asomar por fuera del cuerpo. */
export const corners: Partial<Record<ArtName, string>> = { "phone-ios": "14% / 6.5%", "phone-android": "10% / 4.7%", tablet: "2.4% / 1.7%" };

export function artOf(form: Form, platform: Platform): ArtName {
  if (form === "phone") return platform === "ios" ? "phone-ios" : "phone-android";
  return form;
}
export function bodyRatio(name: ArtName) {
  const { ratio, body } = art[name];
  return (body[2] / body[3]) * ratio;
}

/** Cada equipo tiene su fondo de pantalla, y de él sale el color de todo lo suyo. */
const looks = ["#2f62ff", "#ff5a1f", "#0fa678", "#ee2f7b", "#6b7382", "#eda200"];
const given = new Map<string, number>();
export function look(id: string) {
  // Por orden de llegada, para que dos equipos a la vista no coincidan.
  if (!given.has(id)) given.set(id, given.size);
  const i = given.get(id)! % looks.length;
  return { color: looks[i]!, wall: picture(`fondo-${i}`) };
}
