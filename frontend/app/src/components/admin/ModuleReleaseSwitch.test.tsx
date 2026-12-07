import { describe, expect, it } from 'vitest'
import { render, screen } from '@testing-library/react'
import ModuleReleaseSwitch from './ModuleReleaseSwitch'

const renderSwitch = (ownReleased: boolean, requiredByLabels: string[] = ['Aufgabe']) =>
  render(
    <ModuleReleaseSwitch
      moduleLabel="Bestand"
      tenantName="TBZ"
      cell={{
        key: 'stock',
        released: true,
        enabled: true,
        ownReleased,
        requiredBy: requiredByLabels.length > 0 ? ['chore'] : [],
      }}
      requiredByLabels={requiredByLabels}
      disabled={false}
      onChange={() => undefined}
    />,
  )

describe('ModuleReleaseSwitch', () => {
  it('fixes a carried inventory as released and names who needs it', () => {
    renderSwitch(true)
    const toggle = screen.getByRole('switch')
    expect(toggle).toBeDisabled()
    expect(toggle).toBeChecked()
    expect(screen.getByText('Freigegeben')).toBeInTheDocument()
    expect(screen.getByText('Benötigt von Aufgabe')).toBeInTheDocument()
    expect(screen.queryByText(/gesperrt/)).not.toBeInTheDocument()
  })

  it('says it would be locked without the task', () => {
    renderSwitch(false)
    expect(screen.getByText('Ohne Aufgabe gesperrt')).toBeInTheDocument()
  })

  it('joins several tasks and leaves a free cell switchable', () => {
    renderSwitch(true, ['Aufgabe', 'Pflege'])
    expect(screen.getByText('Benötigt von Aufgabe, Pflege')).toBeInTheDocument()
  })

  it('keeps a cell nobody needs switchable', () => {
    renderSwitch(true, [])
    expect(screen.getByRole('switch')).toBeEnabled()
    expect(screen.queryByText(/Benötigt von/)).not.toBeInTheDocument()
  })
})
