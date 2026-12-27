/** Types for Orbyte plugins (version 1). Editors such as VS Code use this file for hints. */
type Rank = 0 | 1 | 2 | 3; // everyone, subs, VIPs, mods and you
interface ChatMessage { site: 'twitch' | 'youtube' | 'kick'; who: string; /** The site's own number for this person. Names can repeat on YouTube. Empty if the site didn't say. */ uid: string; text: string; rank: Rank }
interface CommandMessage extends ChatMessage { /** The words after the command. */ args: string[] }
interface Activity { site: string; kind: 'follow' | 'sub' | 'resub' | 'member' | 'gift' | 'cheer' | 'tip' | 'superchat' | 'raid' | 'redeem'; who: string; line: string; text?: string; n?: number; money?: string }
interface Scene { id: string; name: string; current: boolean }
interface Source { id: string; name: string; type: string; shown: boolean }
interface Channel { id: string; name: string; volume: number; muted: boolean; mic: boolean }
interface StreamInfo { live: boolean; recording: boolean; /** Seconds. */ liveFor: number; title: string; sites: string[]; dropped: number; /** How many seconds viewers are behind, from Rewind Delay. */ delay: number }

interface Events {
  ready: Orbyte;
  chat: ChatMessage;          // chat.read
  activity: Activity;         // activity
  scene: Scene;               // scenes
  live: { on: boolean };      // stream
  recording: { on: boolean }; // stream
  action: { id: string };     // a hotkey or button from "actions" in plugin.json
  settings: Record<string, any>;
  storage: Record<string, any>;
  theme: Record<string, string>;
  message: any;               // overlays only: what overlay.send sent
}
interface Orbyte {
  version: 1; id: string; settings: Record<string, any>; permissions: string[];
  /** Resolves when Orbyte has answered and settings and storage are loaded. */
  ready: Promise<Orbyte>;
  /** Returns a function that stops listening. */
  on<K extends keyof Events>(event: K, f: (data: Events[K]) => void): () => void;
  scenes: { list(): Promise<Scene[]>; current(): Promise<Scene>; go(idOrName: string): Promise<void> };
  sources: { list(scene?: string): Promise<Source[]>; show(idOrName: string, on: boolean): Promise<void>; text(idOrName: string, text: string): Promise<void> };
  audio: { list(): Promise<Channel[]>; mute(idOrName: string, on: boolean): Promise<void>; volume(idOrName: string, percent: number): Promise<void> };
  chat: { say(text: string, site?: 'twitch' | 'youtube' | 'kick' | 'live'): Promise<void> };
  commands: {
    on(name: string, f: (m: CommandMessage) => void): () => void;
    on(name: string, options: { who?: 'everyone' | 'subs' | 'vips' | 'mods'; /** Seconds between uses. */ wait?: number }, f: (m: CommandMessage) => void): () => void;
  };
  stream: { info(): Promise<StreamInfo> };
  clips: { save(): Promise<void>; replay(): Promise<void> };
  overlay: { send(message: any): Promise<void> };
  storage: { get<T = any>(key: string, other?: T): Promise<T>; all(): Promise<Record<string, any>>; set(key: string, value: any): Promise<void>; remove(key: string): Promise<void> };
  ui: { toast(text: string): Promise<void> };
}
declare const orbyte: Orbyte;
