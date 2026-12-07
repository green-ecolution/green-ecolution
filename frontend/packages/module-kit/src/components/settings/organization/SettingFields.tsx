import { useTranslation } from 'react-i18next'
import { translateIssue } from '@green-ecolution/domain-wasm'
import { useIssueTranslator } from '../../../lib/i18n/validation'
import {
  shownValue,
  type SettingFieldSpec,
  type SettingFieldsDraft,
} from '../../../modules/settingFields'
import SettingValueField from './SettingValueField'

export interface SettingFieldsProps {
  draft: SettingFieldsDraft
  locked: boolean
  fields: readonly SettingFieldSpec[]
  /** Key of the module whose validation texts come first; the core passes none. */
  moduleKey?: string
}

const SettingFields = ({ draft, locked, fields, moduleKey }: SettingFieldsProps) => {
  const { i18n } = useTranslation()
  const translate = useIssueTranslator(moduleKey)
  const { values, texts, issues } = draft
  if (!values || !texts) return null

  return (
    <>
      {fields.map((spec) => {
        const count = shownValue(spec, values[spec.wireKey].inheritedValue)
        const issue = issues[spec.name]
        return (
          <SettingValueField
            key={spec.name}
            label={i18n.t(spec.label)}
            description={i18n.t(spec.description)}
            unit={i18n.t(spec.unit)}
            usual={i18n.t(spec.usual, { count })}
            usualCount={count}
            text={texts[spec.name]}
            error={issue ? translateIssue(issue, translate) : null}
            disabled={locked}
            min={spec.min()}
            max={spec.max()}
            step={spec.step ?? 1}
            onText={(text) => draft.setText(spec.name, text)}
          />
        )
      })}
    </>
  )
}

export default SettingFields
