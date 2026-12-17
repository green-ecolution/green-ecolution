import '@testing-library/jest-dom/vitest'
import { cleanup } from '@testing-library/react'
import { afterEach, beforeAll, afterAll, vi } from 'vitest'
import { createI18n } from '@/lib/i18n'
import { server } from '@green-ecolution/module-kit/testing/mocks/server'
import { registerProbeCatalog } from '@green-ecolution/module-kit/testing/probeManifest'

// The lottie player touches a real canvas on import, which jsdom does not provide
vi.mock('lottie-react', () => ({ LottieLight: () => null }))

// Mock PointerEvent methods for Radix UI components (not available in jsdom)
Element.prototype.hasPointerCapture = vi.fn(() => false)
Element.prototype.setPointerCapture = vi.fn()
Element.prototype.releasePointerCapture = vi.fn()
Element.prototype.scrollIntoView = vi.fn()

// jsdom computes animations from stylesheets but never fires animationend, so Radix
// Presence would keep closed dialogs and drawers mounted
const noAnimations = document.createElement('style')
noAnimations.textContent =
  '*, *::before, *::after { animation: none !important; transition: none !important; }'
document.head.appendChild(noAnimations)

// Mock ResizeObserver (not available in jsdom)
class ResizeObserverMock {
  callback: ResizeObserverCallback
  observe = vi.fn()
  unobserve = vi.fn()
  disconnect = vi.fn()
  constructor(callback: ResizeObserverCallback) {
    this.callback = callback
  }
}
globalThis.ResizeObserver = ResizeObserverMock

// Mock IntersectionObserver (not available in jsdom)
class IntersectionObserverMock {
  callback: IntersectionObserverCallback
  root = null
  rootMargin = ''
  thresholds = []
  observe = vi.fn()
  unobserve = vi.fn()
  disconnect = vi.fn()
  takeRecords = vi.fn(() => [])
  constructor(callback: IntersectionObserverCallback, _options?: IntersectionObserverInit) {
    this.callback = callback
  }
}
globalThis.IntersectionObserver = IntersectionObserverMock as unknown as typeof IntersectionObserver

// Mock window.matchMedia
Object.defineProperty(window, 'matchMedia', {
  writable: true,
  value: vi.fn().mockImplementation((query: string) => ({
    matches: false,
    media: query,
    onchange: null,
    addListener: vi.fn(),
    removeListener: vi.fn(),
    addEventListener: vi.fn(),
    removeEventListener: vi.fn(),
    dispatchEvent: vi.fn(),
  })),
})

// jsdom hardcodes navigator.language/.languages to en-US, but the app defaults to German
Object.defineProperty(window.navigator, 'language', {
  value: 'de-DE',
  configurable: true,
})
Object.defineProperty(window.navigator, 'languages', {
  value: ['de-DE'],
  configurable: true,
})

// Mock sessionStorage
const sessionStorageMock = (() => {
  let store: Record<string, string> = {}
  return {
    getItem: (key: string) => store[key] ?? null,
    setItem: (key: string, value: string) => {
      store[key] = value
    },
    removeItem: (key: string) => {
      delete store[key]
    },
    clear: () => {
      store = {}
    },
  }
})()
Object.defineProperty(window, 'sessionStorage', { value: sessionStorageMock })

// MSW server setup
beforeAll(() => server.listen({ onUnhandledRequest: 'error' }))

// Translations resolve through a module-level i18n instance; any test that renders
// something needs it created first, or getI18n() throws.
beforeAll(async () => registerProbeCatalog(await createI18n()))
afterEach(() => {
  cleanup()
  server.resetHandlers()
  sessionStorageMock.clear()
})
afterAll(() => server.close())
