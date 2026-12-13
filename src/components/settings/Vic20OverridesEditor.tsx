import { useId } from 'react';
import type { Vic20Overrides, Vic20Resolved } from '../../types/vic20';

interface Props {
  value: Vic20Overrides;
  onChange: (value: Vic20Overrides) => void;
  scope: 'global' | 'game';
  resolved?: Vic20Resolved;
  focusStart?: number;
  onControlFocus?: (index: number) => void;
}

const fields = [
  { key: 'region', label: 'Region', options: [['pal', 'PAL'], ['ntsc', 'NTSC']] },
  {
    key: 'memory',
    label: 'Memory expansion',
    options: [
      ['none', 'Unexpanded (none)'],
      ['3k', '3K (Block 0)'],
      ['8k', '8K (Block 1)'],
      ['16k', '16K (Blocks 1+2)'],
      ['24k', '24K (Blocks 1+2+3)'],
      ['all', '32K / All blocks'],
    ],
  },
  { key: 'trueDrive', label: 'True-drive emulation', options: [['true', 'Enabled'], ['false', 'Disabled']] },
  { key: 'virtualDevices', label: 'Virtual device traps', options: [['true', 'Enabled'], ['false', 'Disabled']] },
] as const;

function formatValue(key: string, value: unknown): string {
  if (value == null) return 'Emulator default';
  if (typeof value === 'boolean') return value ? 'Enabled' : 'Disabled';
  if (key === 'memory') {
    const text = String(value).toLowerCase();
    if (text === 'none') return 'Unexpanded';
    if (text === 'all') return '32K / All';
    return text.endsWith('k') ? text.toUpperCase() : `Blocks ${text}`;
  }
  return String(value).toUpperCase();
}

export function Vic20OverridesEditor({ value, onChange, scope, resolved, focusStart = 40, onControlFocus }: Props) {
  const id = useId();
  return (
    <fieldset className="space-y-3">
      <legend className="mb-2 text-sm font-bold text-theme-text">
        {scope === 'global' ? 'VIC-20 emulation defaults' : 'This game’s emulation settings'}
      </legend>
      <p className="text-xs leading-relaxed text-theme-text-muted">
        {scope === 'global'
          ? 'Automatic uses each game’s database and GEMUS settings. Forced defaults can conflict with a game’s requirements. Per-game overrides take priority.'
          : 'Changes apply to desktop VICE (xvic) and RetroArch launches. Inherit uses global overrides, then this game’s GEMUS and database settings.'}
      </p>
      {resolved?.cartridge && (
        <p className="rounded-theme border border-theme-outline-variant bg-theme-surface/50 px-3 py-2 text-xs text-theme-text">
          Cartridge mapping: <span className="font-semibold">{resolved.cartridge}</span> (from GEMUS)
        </p>
      )}
      {fields.map((field, index) => {
        const effective = resolved?.[field.key];
        return (
          <div key={field.key} className="space-y-1">
            <label htmlFor={`${id}-${field.key}`} className="block text-xs font-semibold text-theme-text">{field.label}</label>
            <select
              id={`${id}-${field.key}`}
              className={`focus-idx-${focusStart + index} min-h-11 w-full rounded-theme border border-theme-outline-variant bg-theme-background px-3 text-sm text-theme-text focus-visible:outline-2 focus-visible:outline-theme-primary`}
              value={value[field.key] == null ? '' : String(value[field.key])}
              onFocus={() => onControlFocus?.(focusStart + index)}
              aria-describedby={effective ? `${id}-${field.key}-effective` : undefined}
              onKeyDown={event => { if (['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Enter', ' '].includes(event.key)) event.stopPropagation(); }}
              onChange={event => {
                const next = { ...value };
                const selected = event.target.value;
                if (!selected) delete next[field.key];
                else Object.assign(next, { [field.key]: ['trueDrive', 'virtualDevices'].includes(field.key) ? selected === 'true' : selected });
                onChange(next);
              }}
            >
              <option value="">{scope === 'global' ? 'Automatic from database' : 'Inherit global / database'}</option>
              {field.options.map(([option, label]) => <option key={option} value={option}>{label}</option>)}
            </select>
            {effective && <p id={`${id}-${field.key}-effective`} className="text-xs text-theme-text-muted">Effective: {formatValue(field.key, effective.value)} · {effective.source}</p>}
          </div>
        );
      })}
      <button type="button" className={`focus-idx-${focusStart + 4} min-h-11 rounded-theme border border-theme-outline-variant px-3 text-xs text-theme-text hover:bg-theme-surface focus-visible:outline-2 focus-visible:outline-theme-primary`} onClick={() => onChange({})}>Reset overrides</button>
      {resolved && resolved.warnings.length > 0 && <div role="status" className="space-y-1 text-xs text-theme-text-muted">{resolved.warnings.map((warning, index) => <p key={index}>{warning}</p>)}</div>}
    </fieldset>
  );
}
