import { describe, expect, it, vi } from 'vitest'
import { useState, type ComponentProps } from 'react'
import { render, screen, userEvent } from '../../testing/utils'
import type { SensorResponse } from '@green-ecolution/backend-client'
import type { TargetPickerDialogProps } from '../../modules/types'
import { defineTargetAssignDialog } from './defineTargetAssignDialog'

const sensor = { id: 'eui-1', target: null, location: null } as unknown as SensorResponse
const picked = { target: { module: 'm', kind: 'k', id: 'x' }, label: 'X' }

let mounts = 0
const Picker = ({ mode, selectedId, onSelect }: TargetPickerDialogProps) => {
  const [mount] = useState(() => ++mounts)
  return (
    <div>
      <span>{`mode:${mode} sel:${selectedId ?? '-'} mount:${mount}`}</span>
      <button onClick={() => onSelect(picked)}>pick</button>
    </div>
  )
}

const Dialog = defineTargetAssignDialog({
  Picker,
  size: 'default',
  texts: {
    activate: {
      title: 'common:actions.save',
      description: 'common:actions.archive',
      confirm: 'common:actions.confirm',
    },
    reassign: {
      title: 'common:actions.delete',
      description: 'common:actions.retry',
      confirm: 'common:actions.back',
    },
    saving: 'common:actions.next',
  },
})

const element = (props: Partial<ComponentProps<typeof Dialog>> = {}) => (
  <Dialog
    open
    onOpenChange={vi.fn()}
    mode="activate"
    sensor={sensor}
    pending={false}
    error={null}
    onConfirm={vi.fn()}
    {...props}
  />
)

describe('defineTargetAssignDialog', () => {
  it('words the activate mode', () => {
    render(element())
    expect(screen.getByText('Speichern')).toBeInTheDocument()
    expect(screen.getByText('Archivieren')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Bestätigen' })).toBeInTheDocument()
    expect(screen.getByText(/mode:activate/)).toBeInTheDocument()
  })

  it('words the reassign mode', () => {
    render(element({ mode: 'reassign' }))
    expect(screen.getByText('Löschen')).toBeInTheDocument()
    expect(screen.getByText('Erneut versuchen')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Zurück' })).toBeInTheDocument()
    expect(screen.getByText(/mode:reassign/)).toBeInTheDocument()
  })

  it('enables confirm only with a selection and confirms it', async () => {
    const onConfirm = vi.fn()
    render(element({ onConfirm }))
    const confirm = screen.getByRole('button', { name: 'Bestätigen' })
    expect(confirm).toBeDisabled()

    await userEvent.click(screen.getByText('pick'))
    expect(screen.getByText(/sel:x/)).toBeInTheDocument()
    await userEvent.click(confirm)

    expect(onConfirm).toHaveBeenCalledExactlyOnceWith(picked)
  })

  it('disables cancel and confirm while pending and shows the saving text', async () => {
    const view = render(element())
    await userEvent.click(screen.getByText('pick'))
    view.rerender(element({ pending: true }))

    expect(screen.getByRole('button', { name: 'Abbrechen' })).toBeDisabled()
    expect(screen.getByRole('button', { name: 'Weiter' })).toBeDisabled()
    expect(screen.queryByRole('button', { name: 'Bestätigen' })).not.toBeInTheDocument()
  })

  it('shows the error', () => {
    render(element({ error: 'kaputt' }))
    expect(screen.getByText('kaputt')).toBeInTheDocument()
  })

  it('clears the selection on close and remounts the picker on reopen', async () => {
    const onOpenChange = vi.fn()
    const view = render(element({ onOpenChange }))
    await userEvent.click(screen.getByText('pick'))
    const mountedBefore = mounts

    await userEvent.click(screen.getByRole('button', { name: 'Abbrechen' }))
    expect(onOpenChange).toHaveBeenCalledWith(false)

    view.rerender(element({ open: false }))
    view.rerender(element({ open: true }))

    expect(await screen.findByText(/sel:-/)).toBeInTheDocument()
    expect(mounts).toBeGreaterThan(mountedBefore)
  })
})
