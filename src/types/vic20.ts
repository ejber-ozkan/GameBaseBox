export interface Vic20Overrides {
  region?: 'pal' | 'ntsc';
  memory?: string;
  trueDrive?: boolean;
  virtualDevices?: boolean;
}

export interface Vic20Preferences {
  retroarchConfig?: string;
  global: Vic20Overrides;
  games: Record<string, Vic20Overrides>;
}

export interface Vic20Layers {
  retroarchConfig?: string;
  global: Vic20Overrides;
  game: Vic20Overrides;
}

export interface Vic20ResolvedValue<T> { value: T | null; source: string }
export interface Vic20Resolved {
  region: Vic20ResolvedValue<'pal' | 'ntsc'>;
  memory: Vic20ResolvedValue<string>;
  trueDrive: Vic20ResolvedValue<boolean>;
  virtualDevices: Vic20ResolvedValue<boolean>;
  cartridge: string | null;
  warnings: string[];
}
