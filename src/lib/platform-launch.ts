import type { Settings } from '../contexts/SettingsContext';
import type { LaunchRequest } from './tauri-bridge';
import { PLATFORM_EMULATOR_PROFILES } from './platform-capabilities';
import type { C64Layers, C64Preferences } from '../types/c64';
import type { Vic20Layers, Vic20Preferences } from '../types/vic20';

export function c64Layers(preferences: C64Preferences | undefined, gameId: string): C64Layers {
  return {
    global: preferences?.global ?? {},
    game: preferences?.games?.[gameId] ?? {},
    ...(preferences?.swedish ? { swedish: preferences.swedish } : {}),
    ...(preferences?.danish ? { danish: preferences.danish } : {}),
    ...(preferences?.retroarchConfig ? { retroarchConfig: preferences.retroarchConfig } : {}),
  };
}

export function vic20Layers(preferences: Vic20Preferences | undefined, gameId: string): Vic20Layers {
  return {
    global: preferences?.global ?? {},
    game: preferences?.games?.[gameId] ?? {},
    ...(preferences?.retroarchConfig ? { retroarchConfig: preferences.retroarchConfig } : {}),
  };
}

export type LaunchSource = 'extras' | 'roms';

export interface PlatformLaunchSettings {
  platformId: Settings['activePlatformId'];
  emulatorProfileId: string;
  emulatorPath: string;
  corePath?: string;
  isRetroarch: boolean;
  providerLabel: string;
}

function normalizeBasePath(segment: string | null | undefined): string {
  if (!segment) return '';
  return segment
    .trim()
    .replace(/^["']+|["']+$/g, '')
    .replace(/\\/g, '/')
    .replace(/([^/])\/+$/, '$1');
}

export function buildPlatformAssetPath(
  settings: Settings,
  source: LaunchSource,
  relativePath: string,
): string {
  const platformSettings = settings.platformSettings[settings.activePlatformId];
  let platformBasePath =
    source === 'extras'
      ? platformSettings?.folders.extrasPath || ''
      : platformSettings?.folders.gamesPath || '';

  if (source === 'extras' && !platformBasePath && platformSettings?.folders.gamesPath) {
    const gamesPath = platformSettings.folders.gamesPath.replace(/\\/g, '/').replace(/\/+$/, '');
    if (gamesPath.toLowerCase().endsWith('/games')) {
      platformBasePath = gamesPath.slice(0, -6) + '/Extras';
    } else {
      platformBasePath = gamesPath + '/Extras';
    }
  }

  const basePath = normalizeBasePath(platformBasePath);
  const relativeSegment = normalizeBasePath(relativePath).replace(/^\/+|\/+$/g, '');
  if (!basePath) return relativeSegment;
  if (!relativeSegment) return basePath;
  return basePath + (basePath.endsWith('/') ? '' : '/') + relativeSegment;
}

export function getPlatformLaunchSettings(settings: Settings): PlatformLaunchSettings {
  const platformId = settings.activePlatformId;
  const platformSettings = settings.platformSettings[platformId];
  const emulatorProfileId =
    platformId === 'c64'
      ? settings.preferredEmulator === 'retroarch'
        ? 'retroarch-c64'
        : 'vice-c64'
      : platformSettings.emulator.preferredEmulatorProfileId;
  const emulatorProfile = PLATFORM_EMULATOR_PROFILES[emulatorProfileId];
  const isRetroarch = emulatorProfile?.emulatorType === 'retroarch';
  const emulatorPath =
    platformSettings.emulator.executablePaths[emulatorProfileId]
    || (emulatorProfileId === 'vice-c64' ? settings.emulatorPath : '')
    || (emulatorProfileId === 'retroarch-c64' ? settings.retroarchPath : '');
  const corePath = isRetroarch
    ? platformSettings.emulator.corePaths[emulatorProfileId]
      || (emulatorProfileId === 'retroarch-c64' ? settings.retroarchCorePath : '')
    : undefined;

  return {
    platformId,
    emulatorProfileId,
    emulatorPath,
    corePath,
    isRetroarch,
    providerLabel: emulatorProfile?.displayName ?? emulatorProfileId,
  };
}

export function buildLaunchRequest(
  settings: Settings,
  source: LaunchSource,
  relativePath: string,
  game: {
    id: number | string;
    trueDriveEmu?: boolean | null;
    isPal?: boolean | null;
  },
): LaunchRequest {
  const launchSettings = getPlatformLaunchSettings(settings);

  return {
    platform_id: launchSettings.platformId,
    ...(launchSettings.platformId === 'c64' && settings.c64Emulation
      ? { c64: c64Layers(settings.c64Emulation, game.id.toString()) } : {}),
    ...(launchSettings.platformId === 'vic20' && settings.vic20Emulation
      ? { vic20: vic20Layers(settings.vic20Emulation, game.id.toString()) } : {}),
    emulator_profile_id: launchSettings.emulatorProfileId,
    emulator_path: launchSettings.emulatorPath,
    rom_path: buildPlatformAssetPath(settings, source, relativePath),
    true_drive_emulation: game.trueDriveEmu ?? false,
    is_pal: game.isPal ?? true,
    game_id: game.id.toString(),
    core_path: launchSettings.isRetroarch ? launchSettings.corePath : undefined,
    boot_disk_path: settings.platformSettings[settings.activePlatformId]?.folders.bootDiskPath?.trim() || undefined,
  };
}
