import { useTranslation } from 'react-i18next'
import type { ColoringChoiceEntry } from './useContributedColoring'

interface ColoringChoiceProps {
  choices: ColoringChoiceEntry[]
  choice: string | undefined
  onChoose: (key: string) => void
}

const ColoringChoice = ({ choices, choice, onChoose }: ColoringChoiceProps) => {
  const { t } = useTranslation('common', { keyPrefix: 'map.coloringChoice' })
  if (choices.length < 2) return null

  return (
    <label className="flex items-center gap-2 rounded-xl bg-white px-3 py-2 text-sm shadow-cards">
      <span className="font-semibold text-dark-800">{t('label')}</span>
      <select
        value={choice}
        onChange={(event) => onChoose(event.target.value)}
        className="rounded-lg border border-dark-200 bg-white px-2 py-1"
      >
        {choices.map(({ key, label }) => (
          <option key={key} value={key}>
            {label}
          </option>
        ))}
      </select>
    </label>
  )
}

export default ColoringChoice
