import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { Vic20ViceCheck } from './Vic20ViceCheck';

const check = vi.hoisted(() => vi.fn());
vi.mock('../../lib/tauri-bridge', () => ({ checkVic20Vice: check }));

describe('VIC-20 VICE compatibility feedback', () => {
  it('reports the detected xvic build and switch style for the configured executable', async () => {
    check.mockResolvedValue({ version: 'xvic (VICE 3.9)', driveSwitches: 'Per-drive', virtualDeviceSwitches: 'Per-device traps' });
    render(<Vic20ViceCheck executablePath="/Applications/VICE/xvic.app" />);
    fireEvent.click(screen.getByRole('button', { name: 'Check VICE compatibility' }));
    expect(check).toHaveBeenCalledWith('/Applications/VICE/xvic.app');
    expect((await screen.findByRole('status')).textContent).toContain('VICE 3.9');
  });
});
