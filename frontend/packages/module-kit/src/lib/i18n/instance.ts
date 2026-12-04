import type { i18n as I18n } from 'i18next'
import type { Language } from './languages'

type LanguageLoader = (instance: I18n, lng: Language) => Promise<void>

let current: { instance: I18n; load: LanguageLoader } | undefined

/** Called once by the host after it created the instance; `load` brings a language's catalogs in. */
export function installI18n(instance: I18n, load: LanguageLoader): void {
  current = { instance, load }
}

function installed() {
  if (!current) throw new Error('i18n: createI18n() has not completed yet')
  return current
}

export function getI18n(): I18n {
  return installed().instance
}

export async function loadLanguage(lng: Language): Promise<void> {
  const { instance, load } = installed()
  await load(instance, lng)
}

/** Loads the target language's chunk before switching, so no render sees raw keys. */
export async function switchLanguage(lng: Language): Promise<void> {
  await loadLanguage(lng)
  await getI18n().changeLanguage(lng)
}
