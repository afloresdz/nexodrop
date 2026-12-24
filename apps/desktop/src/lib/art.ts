import info from "../art/art.json";
import type { Form, Platform } from "./types";

const files = import.meta.glob<string>("../art/*.webp", { eager: true, query: "?url", import: "default" });
export const picture = (name: string) => files[`../art/${name}.webp`]!;

type Box = [number, number, number, number];
interface Art {
  /** Ancho natural del aparato en la fila. */
  w: number;
  /** Todo en % de la imagen: el cuerpo del aparato, sin la sombra, y el hueco de la pantalla. */
  ratio: number; body: Box; screen?: Box;
  /** Contorno de la pantalla, en % de su caja: x, y, x, y… */
  clip?: number[];
}
export const art = info as unknown as Record<string, Art>;

/** Dibujo de un equipo. Uno con una versión más nueva puede decir una familia que aquí no existe. */
export function drawing(d: { look: string; form: Form; platform: Platform }) {
  if (d.look in art) return d.look;
  if (d.form === "phone") return d.platform === "ios" ? "phone-ios" : "phone-android";
  return d.form;
}
export const cans = (h: { look: string }) => (h.look in art ? h.look : "headphones");

export function bodyRatio(name: string) {
  const { ratio, body } = art[name]!;
  return (body[2] / body[3]) * ratio;
}
/** Alto con el que un aparato cabe en un hueco. */
export const fit = (name: string, w: number, h: number) => Math.min(h, w / bodyRatio(name));

export const outline = (name: string) => {
  const c = art[name]!.clip;
  return c && `polygon(${c.map((v, i) => (i % 2 ? "" : i ? "," : "") + v + "%").join(" ")})`;
};

/** Los aspectos que se pueden elegir. Son dibujos propios inspirados en cada familia, sin logotipos. */
export type Shelf = { name: string; items: [look: string, label: string][] };
export const devices: Shelf[] = [
  { name: "Portátiles", items: [
    ["macbook-pro", "MacBook Pro"], ["macbook-pro-negro", "MacBook Pro negro"], ["macbook-air", "MacBook Air"], ["macbook-air-noche", "MacBook Air azul"],
    ["thinkpad", "ThinkPad"], ["lenovo-yoga", "Yoga"], ["lenovo-legion", "Legion"], ["dell-xps", "Dell XPS"], ["dell", "Dell Latitude"], ["alienware", "Alienware"],
    ["asus-zenbook", "Zenbook"], ["asus-vivobook", "Vivobook"], ["asus-rog", "ROG"], ["surface-laptop", "Surface Laptop"], ["hp-spectre", "HP Spectre"], ["hp", "HP"],
    ["razer-blade", "Razer Blade"], ["galaxy-book", "Galaxy Book"], ["lg-gram", "LG gram"], ["gaming", "Gaming"], ["laptop", "Portátil"],
  ] },
  { name: "Torres", items: [
    ["torre-pecera", "Pecera"], ["torre-pecera-blanca", "Pecera blanca"], ["torre-malla", "Malla RGB"], ["torre-madera", "Madera"],
    ["torre-madera-blanca", "Madera blanca"], ["torre-cubo", "Mini-ITX"], ["torre-alien", "Alienware Aurora"], ["torre-sobria", "Sobria"],
  ] },
  { name: "Sobremesa", items: [
    ["imac", "iMac"], ["mac-mini", "Mac mini"], ["mac-studio", "Mac Studio"], ["mini-pc", "Mini PC"], ["todo-en-uno", "Todo en uno"], ["desktop", "Monitor"],
    ["steam-deck", "Steam Deck"], ["rog-ally", "ROG Ally"],
  ] },
  { name: "Móviles", items: [
    ["iphone-17-pro", "iPhone 17 Pro"], ["iphone-pro", "iPhone Pro"], ["iphone", "iPhone 16 y 17"], ["iphone-air", "iPhone Air"], ["iphone-notch", "iPhone 12 a 15"], ["iphone-se", "iPhone SE"],
    ["galaxy-ultra", "Galaxy Ultra"], ["galaxy-s", "Galaxy S"], ["galaxy-flip", "Galaxy Z Flip"], ["galaxy-fold", "Galaxy Z Fold"], ["pixel", "Pixel 9 y 10"], ["pixel-visor", "Pixel 6 a 8"],
    ["xiaomi-ultra", "Xiaomi Ultra"], ["xiaomi", "Xiaomi"], ["oneplus", "OnePlus"], ["nothing", "Nothing Phone"], ["motorola", "Motorola"], ["xperia", "Xperia"], ["phone-ios", "iPhone blanco"], ["phone-android", "Móvil Android"],
  ] },
  { name: "Tabletas", items: [["ipad-pro", "iPad Pro"], ["galaxy-tab", "Galaxy Tab"], ["surface-pro", "Surface Pro"], ["tablet", "Tableta"]] },
];
export const headsets: Shelf[] = [
  { name: "De diadema", items: [
    ["airpods-max", "AirPods Max"], ["airpods-max-noche", "AirPods Max azules"], ["sony-xm", "Sony WH-1000XM"], ["sony-xm-plata", "Sony WH plata"], ["bose-qc", "Bose QuietComfort"], ["beats", "Beats"],
    ["sennheiser", "Sennheiser Momentum"], ["marshall", "Marshall"], ["jbl", "JBL"], ["nothing-headphone", "Nothing Headphone"], ["headset-gaming", "Gaming con micro"], ["headphones", "Cascos"],
  ] },
  { name: "De botón", items: [
    ["airpods-pro", "AirPods Pro"], ["airpods", "AirPods"], ["galaxy-buds", "Galaxy Buds"], ["pixel-buds", "Pixel Buds"], ["sony-wf", "Sony WF-1000XM"], ["bose-buds", "Bose Earbuds"], ["beats-buds", "Beats Buds"],
    ["nothing-ear", "Nothing Ear"], ["jbl-buds", "JBL"], ["earbuds", "Auriculares"],
  ] },
];

/** Cada equipo tiene su fondo de pantalla, y de él sale el color de todo lo suyo. */
const skins = ["#2f62ff", "#ff5a1f", "#0fa678", "#ee2f7b", "#6b7382", "#eda200"];
const given = new Map<string, number>();
export function skin(id: string) {
  // Por orden de llegada, para que dos equipos a la vista no coincidan.
  if (!given.has(id)) given.set(id, given.size);
  const i = given.get(id)! % skins.length;
  return { color: skins[i]!, wall: picture(`fondo-${i}`) };
}
