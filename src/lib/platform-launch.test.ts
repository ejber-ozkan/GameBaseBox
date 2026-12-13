import { describe, expect, it } from 'vitest';
import { buildLaunchRequest, buildPlatformAssetPath } from './platform-launch';
import { defaultSettings, type Settings } from '../contexts/SettingsContext';
import { createDefaultPlatformSettingsMap } from './platform-capabilities';

describe('buildPlatformAssetPath', () => {
  it('passes independent C64 global and per-game overrides to either emulator', () => {
    const settings = { ...defaultSettings, c64Emulation: {
      global: { region: 'ntsc' }, games: { '2813': { region: 'pal', trueDrive: false } },
    } } as Settings;
    const request = buildLaunchRequest(settings, 'roms', 'flimbo.zip', { id: 2813 });
    expect(request).toHaveProperty('c64', {
      global: { region: 'ntsc' }, game: { region: 'pal', trueDrive: false },
    });
    const other = buildLaunchRequest({ ...settings, activePlatformId: 'atari800' }, 'roms', 'game.atr', { id: 2813 });
    expect(other).not.toHaveProperty('c64');
  });

  it('passes independent VIC-20 global and per-game overrides only for vic20', () => {
    const settings = {
      ...defaultSettings,
      activePlatformId: 'vic20',
      vic20Emulation: {
        global: { region: 'pal' },
        games: { '28': { memory: '16k', trueDrive: false } },
      },
    } as Settings;
    const request = buildLaunchRequest(settings, 'roms', 'bongo.prg', { id: 28 });
    expect(request).toHaveProperty('vic20', {
      global: { region: 'pal' },
      game: { memory: '16k', trueDrive: false },
    });
    expect(request).not.toHaveProperty('c64');
    const c64Req = buildLaunchRequest({ ...settings, activePlatformId: 'c64' }, 'roms', 'game.d64', { id: 28 });
    expect(c64Req).not.toHaveProperty('vic20');
  });
  const baseSettings: Settings = {
    ...defaultSettings,
    activePlatformId: 'atarist',
    platformSettings: {
      ...createDefaultPlatformSettingsMap(),
      atarist: {
        ...createDefaultPlatformSettingsMap().atarist,
        folders: {
          ...createDefaultPlatformSettingsMap().atarist.folders,
          gamesPath: 'D:\\GameBase\\AtariST\\Games',
          extrasPath: 'D:\\GameBase\\AtariST\\Extras',
          screenshotsPath: '',
          musicPath: '',
        },
      },
    },
  };

  it.each([
    ['/home/user/Games', '/home/user/Games/nested/game.zip'],
    ['/', '/nested/game.zip'],
    ['\\\\server\\share\\Games\\', '//server/share/Games/nested/game.zip'],
    ['  "/home/user/My Games/"  ', '/home/user/My Games/nested/game.zip'],
    ['C:\\Games/', 'C:/Games/nested/game.zip'],
    ['C:\\', 'C:/nested/game.zip'],
  ])('preserves the configured base root %s', (gamesPath, expected) => {
    const settings = structuredClone(baseSettings);
    settings.platformSettings.atarist.folders.gamesPath = gamesPath;

    expect(buildPlatformAssetPath(settings, 'roms', '/nested\\game.zip/')).toBe(expected);
  });

  it.each([
    ['/home/user/Games/', '/home/user/Extras/nested/game.zip'],
    ['/', '/Extras/nested/game.zip'],
    ['\\\\server\\share\\Games', '//server/share/Extras/nested/game.zip'],
    ['C:\\Library', 'C:/Library/Extras/nested/game.zip'],
  ])('preserves the root of the blank-Extras fallback for %s', (gamesPath, expected) => {
    const settings = structuredClone(baseSettings);
    settings.platformSettings.atarist.folders.gamesPath = gamesPath;
    settings.platformSettings.atarist.folders.extrasPath = '';

    expect(buildPlatformAssetPath(settings, 'extras', 'nested\\game.zip')).toBe(expected);
  });

  it('builds full extras path with normalized forward slashes', () => {
    const fullPath = buildPlatformAssetPath(
      baseSettings,
      'extras',
      'HardDisk\\AFTERBUR.ZIP',
    );
    expect(fullPath).toBe('D:/GameBase/AtariST/Extras/HardDisk/AFTERBUR.ZIP');
  });

  it('strips surrounding quotes and whitespace from paths copied from Windows Explorer', () => {
    const quotedSettings: Settings = {
      ...baseSettings,
      activePlatformId: 'atarist',
      platformSettings: {
        ...baseSettings.platformSettings,
        atarist: {
          ...baseSettings.platformSettings.atarist,
          folders: {
            ...baseSettings.platformSettings.atarist.folders,
            extrasPath: '  "D:\\GameBase\\AtariST\\Extras"  ',
          },
        },
      },
    };

    const fullPath = buildPlatformAssetPath(
      quotedSettings,
      'extras',
      'HardDisk\\AFTERBUR.ZIP',
    );
    expect(fullPath).toBe('D:/GameBase/AtariST/Extras/HardDisk/AFTERBUR.ZIP');
  });

  it('falls back to Games/Extras when extrasPath is blank', () => {
    const blankExtrasSettings: Settings = {
      ...baseSettings,
      activePlatformId: 'atarist',
      platformSettings: {
        ...baseSettings.platformSettings,
        atarist: {
          ...baseSettings.platformSettings.atarist,
          folders: {
            ...baseSettings.platformSettings.atarist.folders,
            extrasPath: '',
          },
        },
      },
    };

    const fullPath = buildPlatformAssetPath(
      blankExtrasSettings,
      'extras',
      'STX\\Afterburner.zip',
    );
    expect(fullPath).toBe('D:/GameBase/AtariST/Extras/STX/Afterburner.zip');
  });
});
