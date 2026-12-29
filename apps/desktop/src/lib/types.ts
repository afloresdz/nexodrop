export type Platform = "macos" | "windows" | "linux" | "ios" | "android" | "unknown";
export type Form = "phone" | "tablet" | "laptop" | "desktop";
export type Visibility = "hidden" | "trusted" | "everyone";
export type Prefs = { clipboard: boolean; autoAccept: boolean; headsets: boolean };

export interface Me {
  id: string; name: string; platform: Platform; form: Form; look: string; customLook: boolean;
  battery: number | null; charging: boolean; visibility: Visibility;
  clipboard: boolean; followAudio: boolean; downloads: string; port: number; hasAudio: boolean;
  /** Los emparejados con este equipo y los que no se comparten en ninguno. */
  headsets: { address: string; name: string; shared: boolean }[];
  /** Tiene otros equipos de la misma persona. */
  family: boolean;
  /** Una VPN de este equipo no deja pasar la red local. */
  lanHidden: boolean;
  /** Cómo va lo de actualizarse, si esta copia puede. */
  update: Update | null;
}
export interface Update {
  auto: boolean;
  /** `idle`: aún no se sabe. `ready`: bajada, falta cambiarla. `manual`: aquí la instala la persona. */
  stage: "idle" | "latest" | "busy" | "ready" | "manual";
  version: string | null;
}
export type Via = "tailscale" | "vpn" | "internet";
export interface Device {
  id: string; name: string; platform: Platform; form: Form; look: string; customLook: boolean;
  battery: number | null; charging: boolean; trusted: boolean; online: boolean; prefs: Prefs;
  /** De la misma persona: se empareja y se quita en todos a la vez. */
  family: boolean;
  /** Por dónde va la conexión, si no es por la red local. */
  via: Via | null;
}
export interface Headset {
  address: string; name: string; look: string; customLook: boolean; battery: number | null;
  on: string | null; known: string[]; moving: boolean;
}
export interface Transfer {
  id: number; at: number; device: string; deviceName: string; outgoing: boolean; title: string;
  files: number; size: number; done: number;
  /** Bytes por segundo: los de ahora o, al terminar, la media. */
  rate: number;
  /** La velocidad en cada sesentavo que ya ha pasado, si está en marcha. */
  speeds: number[];
  state: "waiting" | "active" | "done" | "declined" | "cancelled" | "failed";
  error: string | null; paths: string[];
}
export interface Clip { id: number; origin: string; at: number; image: [number, number] | null; text: string }
export interface Prompt {
  id: number; device: string; deviceName: string; platform: Platform; form: Form; look: string; trusted: boolean;
  kind:
    | { type: "pair"; code: string; answered: boolean; joinable: boolean }
    | { type: "files"; title: string; files: number; size: number };
}
export interface Snapshot {
  me: Me; devices: Device[]; headsets: Headset[]; transfers: Transfer[]; clips: Clip[]; prompts: Prompt[];
}

export type FileDrag =
  | { type: "over"; x: number; y: number }
  | { type: "drop"; x: number; y: number; files: string[] }
  | { type: "leave" };

/** Lo que otra app comparte con NexoDrop desde el sistema: archivos o un texto. */
export interface Shared { id: number; title: string; files: number; size: number | null; text: string | null }

/** Lo que la interfaz necesita del motor. Lo cumplen Tauri y la demostración. */
export interface Bridge {
  demo: boolean;
  onState(cb: (s: Snapshot) => void): void;
  onFileDrag(cb: (e: FileDrag) => void): void;
  send(device: string, files: string[]): Promise<void>;
  pickAndSend(device: string, folder: boolean): Promise<void>;
  pickDownloads(): Promise<void>;
  cancel(transfer: number): Promise<void>;
  reveal(transfer: number): Promise<void>;
  clearTransfers(): Promise<void>;
  /** `mine` solo cuenta al emparejar: el otro equipo es de la misma persona. */
  answer(prompt: number, accept: boolean, mine: boolean): Promise<void>;
  pair(device: string): Promise<void>;
  pairAddress(address: string): Promise<void>;
  /** De la familia, lo quita en todos; el propio, se va de ella. */
  forget(device: string): Promise<void>;
  setName(name: string): Promise<void>;
  setVisibility(v: Visibility): Promise<void>;
  setClipboard(on: boolean): Promise<void>;
  setFollowAudio(on: boolean): Promise<void>;
  setPrefs(device: string, prefs: Prefs): Promise<void>;
  /** `null` vuelve al aspecto detectado. */
  setLook(device: string, look: string | null): Promise<void>;
  setHeadsetLook(address: string, look: string | null): Promise<void>;
  /** Vale para todos los equipos de la persona. */
  shareHeadset(address: string, shared: boolean): Promise<void>;
  moveHeadset(address: string, to: string): Promise<void>;
  copyAgain(clip: number): Promise<void>;
  clearClips(): Promise<void>;
  clipImage(clip: number): Promise<string | null>;
  openUrl(device: string, url: string): Promise<void>;
  addresses(): Promise<string[]>;
  onShared(cb: (what: Shared) => void): void;
  /** Devuelve el envío, si son archivos. `open` abre el enlace allí en lugar de copiarlo. */
  shareTo(device: string, open: boolean): Promise<number | null>;
  /** `main` abre la ventana de siempre en su lugar. */
  closeShare(main: boolean): Promise<void>;
  /** Si NexoDrop está en el menú Compartir del sistema. Sin respuesta, aquí no se puede. */
  shareMenu(): Promise<boolean | null>;
  setShareMenu(on: boolean): Promise<void>;
  setAutoUpdate(on: boolean): Promise<void>;
  lookForUpdate(): Promise<void>;
  /** Cierra la app y abre la nueva o, si aquí no se puede, lleva a la descarga. */
  updateNow(): Promise<void>;
}
