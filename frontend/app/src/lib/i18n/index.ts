import i18next, { type i18n as I18n } from 'i18next'
import LanguageDetector from 'i18next-browser-languagedetector'
import { initReactI18next } from 'react-i18next'
import { moduleManifests } from '@green-ecolution/module-kit/modules/registry'
import { installI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import { ensureLanguage } from './load'
import {
  DEFAULT_NAMESPACE,
  FALLBACK_LANGUAGE,
  NAMESPACES,
  SUPPORTED_LANGUAGES,
  languageOf,
} from '@green-ecolution/module-kit/lib/i18n/languages'

export const ALL_NAMESPACES: readonly string[] = [
  ...NAMESPACES,
  ...moduleManifests.flatMap((manifest) => manifest.i18n.namespaces),
]

export async function createI18n(): Promise<I18n> {
  const instance = i18next.createInstance()

  await instance
    .use(LanguageDetector)
    .use(initReactI18next)
    .init({
      fallbackLng: FALLBACK_LANGUAGE,
      supportedLngs: SUPPORTED_LANGUAGES,
      nonExplicitSupportedLngs: true,
      // i18next pushes every namespace added later into this array; keep the export intact.
      ns: [...ALL_NAMESPACES],
      defaultNS: DEFAULT_NAMESPACE,
      resources: {},
      detection: {
        order: ['querystring', 'localStorage', 'navigator'],
        lookupQuerystring: 'lng',
        lookupLocalStorage: 'gec.language',
        caches: ['localStorage'],
      },
      // Single braces, because both pre-existing catalogs already use `{min}`,
      // `{max}` and `{status}` and are wire-contract with the backend.
      interpolation: { prefix: '{', suffix: '}', escapeValue: false },
      returnNull: false,
      saveMissing: import.meta.env.DEV,
      missingKeyHandler: (_lngs, ns, key, fallbackValue) => {
        const message = `i18n: missing key ${ns}:${key}`
        // A key present in German but not yet in English renders via the
        // fallback and is expected mid-extraction. Missing everywhere is a bug.
        if (fallbackValue && fallbackValue !== key) console.warn(message)
        else throw new Error(message)
      },
    })

  await ensureLanguage(instance, languageOf(instance.resolvedLanguage ?? instance.language))
  installI18n(instance, ensureLanguage)
  return instance
}
