import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { Vic20OverridesEditor } from './Vic20OverridesEditor';

describe('VIC-20 override controls', () => {
  it('offers database defaults globally and explicit region, memory, and drive settings', () => {
    const onChange = vi.fn();
    render(<Vic20OverridesEditor value={{}} onChange={onChange} scope="global" />);
    const region = screen.getByLabelText('Region');
    expect((region as HTMLSelectElement).selectedOptions[0].textContent).toBe('Automatic from database');
    fireEvent.change(region, { target: { value: 'pal' } });
    expect(onChange).toHaveBeenCalledWith({ region: 'pal' });
    fireEvent.change(screen.getByLabelText('Memory expansion'), { target: { value: '16k' } });
    expect(onChange).toHaveBeenLastCalledWith({ memory: '16k' });
    fireEvent.change(screen.getByLabelText('True-drive emulation'), { target: { value: 'false' } });
    expect(onChange).toHaveBeenLastCalledWith({ trueDrive: false });
  });

  it('removes a game override when choosing inherit and displays cartridge mapping', () => {
    const onChange = vi.fn();
    render(
      <Vic20OverridesEditor
        value={{ region: 'pal', memory: '8k' }}
        onChange={onChange}
        scope="game"
        resolved={{
          region: { value: 'pal', source: 'Game override' },
          memory: { value: '8k', source: 'Game override' },
          trueDrive: { value: false, source: 'Database' },
          virtualDevices: { value: true, source: 'Derived from true-drive' },
          cartridge: '$2000 + $A000',
          warnings: [],
        }}
      />,
    );
    expect(screen.getByText('$2000 + $A000')).toBeTruthy();
    fireEvent.change(screen.getByLabelText('Region'), { target: { value: '' } });
    expect(onChange).toHaveBeenCalledWith({ memory: '8k' });
    expect(screen.getAllByRole('option', { name: 'Inherit global / database' }).length).toBe(4);
  });

  it('resets all game overrides with one action', () => {
    const onChange = vi.fn();
    render(<Vic20OverridesEditor value={{ region: 'pal', memory: '16k' }} onChange={onChange} scope="game" />);
    fireEvent.click(screen.getByRole('button', { name: 'Reset overrides' }));
    expect(onChange).toHaveBeenCalledWith({});
  });
});
