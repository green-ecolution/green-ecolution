import { Suspense } from 'react'
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { render, screen, userEvent } from '../../../testing/utils'
import { getI18n } from '../../../lib/i18n/instance'
import type { ValidationIssue } from '@green-ecolution/domain-wasm'
import {
  defineModuleSettings,
  type SettingFieldSpec,
  type SettingFieldsDraft,
} from '../../../modules/settingFields'
import type { I18nKey } from '../../../modules/types'
import SettingFields from './SettingFields'

const NAMESPACE = 'settingsProbe'
const key = (name: string) => `${NAMESPACE}:${name}` as I18nKey

const catalog = {
  amount: {
    label: 'Menge',
    hint: 'Menge je Ding.',
    unit: 'Liter',
    usual_one: '{count} Liter',
    usual_other: '{count} Liter',
  },
  hold: {
    label: 'Haltezeit',
    hint: 'So lange hält der Zustand.',
    unit: 'Stunden',
    usual_one: '{count} Stunde',
    usual_other: '{count} Stunden',
  },
}

beforeAll(() => {
  for (const lng of ['de', 'en']) {
    getI18n().addResourceBundle(lng, NAMESPACE, catalog, true, true)
  }
})

const fields: SettingFieldSpec[] = [
  {
    name: 'amount',
    wireKey: 'amount_liters',
    label: key('amount.label'),
    description: key('amount.hint'),
    unit: key('amount.unit'),
    usual: key('amount.usual'),
    validate: () => null,
    min: () => 1,
    max: () => 500,
  },
  {
    name: 'holdHours',
    wireKey: 'hold_secs',
    label: key('hold.label'),
    description: key('hold.hint'),
    unit: key('hold.unit'),
    usual: key('hold.usual'),
    validate: () => null,
    min: () => 1,
    max: () => 720,
    step: 0.5,
    scale: 3600,
  },
]

const holdIssue: ValidationIssue = {
  path: 'holdHours',
  field: 'hold',
  key: 'hold.range',
  params: { min: 1, max: 720 },
}

const draft = (overrides: Partial<SettingFieldsDraft> = {}): SettingFieldsDraft => ({
  loading: false,
  loadError: null,
  dirty: false,
  valid: true,
  reset: vi.fn(),
  save: vi.fn(),
  values: {
    amount_liters: { value: 120, inheritedValue: 80 },
    hold_secs: { value: 86_400, inheritedValue: 7_200 },
  },
  texts: { amount: '120', holdHours: '24' },
  issues: { amount: null, holdHours: null },
  setText: vi.fn(),
  ...overrides,
})

describe('SettingFields', () => {
  it('renders one field per declaration, in declaration order', () => {
    render(<SettingFields draft={draft()} locked={false} fields={fields} />)

    const inputs = screen.getAllByRole('spinbutton')
    expect(inputs).toHaveLength(2)
    expect(inputs[0]).toHaveAccessibleName('Menge')
    expect(inputs[0]).toHaveValue(120)
    expect(inputs[0]).toHaveAttribute('step', '1')
    expect(inputs[0]).toHaveAttribute('max', '500')
    expect(inputs[1]).toHaveAccessibleName('Haltezeit')
    expect(inputs[1]).toHaveValue(24)
    expect(inputs[1]).toHaveAttribute('step', '0.5')
    expect(inputs[1]).toHaveAttribute('min', '1')
  })

  it('words the usual value in the shown unit', () => {
    render(<SettingFields draft={draft()} locked={false} fields={fields} />)

    expect(screen.getByText(/80 Liter/)).toBeInTheDocument()
    expect(screen.getByText(/2 Stunden/)).toBeInTheDocument()
    expect(screen.getByText('Menge je Ding.')).toBeInTheDocument()
  })

  it('shows the issue of a field', () => {
    render(
      <SettingFields
        draft={draft({ issues: { amount: null, holdHours: holdIssue } })}
        locked={false}
        fields={fields}
        moduleKey="probe"
      />,
    )

    expect(screen.getByRole('alert')).toHaveTextContent('hold.range')
    expect(screen.getByRole('spinbutton', { name: 'Haltezeit' })).toHaveAttribute(
      'aria-invalid',
      'true',
    )
  })

  it('hands a typed text to the draft by field name', async () => {
    const setText = vi.fn()
    render(<SettingFields draft={draft({ setText })} locked={false} fields={fields} />)

    await userEvent.type(screen.getByRole('spinbutton', { name: 'Haltezeit' }), '5')

    expect(setText).toHaveBeenLastCalledWith('holdHours', '245')
  })

  it('disables the inputs when locked', () => {
    render(<SettingFields draft={draft()} locked fields={fields} />)

    for (const input of screen.getAllByRole('spinbutton')) expect(input).toBeDisabled()
  })

  it('renders nothing until the values and the draft exist', () => {
    render(
      <SettingFields draft={draft({ values: null, texts: null })} locked={false} fields={fields} />,
    )

    expect(screen.queryAllByRole('spinbutton')).toEqual([])
    expect(screen.queryByText('Menge')).not.toBeInTheDocument()
  })

  it('is the section of a module settings declaration', async () => {
    const { Section } = defineModuleSettings({ moduleKey: 'probe', fields })

    render(
      <Suspense fallback={null}>
        <Section draft={draft()} locked={false} />
      </Suspense>,
    )

    expect(await screen.findByRole('spinbutton', { name: 'Haltezeit' })).toHaveValue(24)
  })
})
