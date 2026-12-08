/* eslint-disable @typescript-eslint/ban-ts-comment */
// @ts-nocheck - Tests use ad-hoc routes not in the generated route tree
import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it } from 'vitest'
import {
  createRootRoute,
  createRoute,
  createRouter,
  createMemoryHistory,
  RouterProvider,
  Outlet,
} from '@tanstack/react-router'
import Blocks from './Blocks'
import type { Block } from '@/lib/handbook/types'

function renderBlocks(blocks: Block[]) {
  const rootRoute = createRootRoute({ component: () => <Outlet /> })

  const indexRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: '/',
    component: () => <Blocks blocks={blocks} />,
  })

  const helpRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: '/help/$slug',
    component: () => <div data-testid="help-page">Help</div>,
  })

  const mapRoute = createRoute({
    getParentRoute: () => rootRoute,
    path: '/map',
    component: () => <div data-testid="map-page">Map</div>,
  })

  const routeTree = rootRoute.addChildren([indexRoute, helpRoute, mapRoute])
  const router = createRouter({
    routeTree,
    history: createMemoryHistory({ initialEntries: ['/'] }),
  })

  return render(<RouterProvider router={router} />)
}

describe('Blocks', () => {
  it('renders a heading with its anchor as id', async () => {
    renderBlocks([{ kind: 'heading', level: 2, text: 'Board', anchor: 'board' }])

    await waitFor(() => {
      expect(screen.getByRole('heading', { name: 'Board', level: 2 })).toHaveAttribute(
        'id',
        'board',
      )
    })
  })

  it('renders inline emphasis and technical values', async () => {
    renderBlocks([
      {
        kind: 'paragraph',
        children: [
          { kind: 'strong', children: [{ kind: 'text', value: 'Art' }] },
          { kind: 'text', value: ' ist ' },
          { kind: 'code', value: 'Tilia' },
        ],
      },
    ])

    await waitFor(() => {
      expect(screen.getByText('Art').tagName).toBe('STRONG')
    })
    expect(screen.getByText('Tilia').tagName).toBe('CODE')
  })

  it('renders steps as an ordered list and bullets as an unordered one', async () => {
    const items = [[{ kind: 'text', value: 'Eins' } as const]]

    const steps = renderBlocks([{ kind: 'steps', items }])
    await waitFor(() => {
      expect(steps.container.querySelector('ol')).not.toBeNull()
    })
    steps.unmount()

    const bullets = renderBlocks([{ kind: 'list', items }])
    await waitFor(() => {
      expect(bullets.container.querySelector('ul')).not.toBeNull()
    })
  })

  it('renders a callout as an alert', async () => {
    renderBlocks([
      {
        kind: 'callout',
        tone: 'warning',
        children: [{ kind: 'paragraph', children: [{ kind: 'text', value: 'Achtung.' }] }],
      },
    ])

    await waitFor(() => {
      expect(screen.getByRole('alert')).toHaveTextContent('Achtung.')
    })
    const alert = screen.getByRole('alert')
    expect(alert.querySelectorAll('p')).toHaveLength(1)
  })

  it('renders a figure with its caption', async () => {
    renderBlocks([{ kind: 'figure', image: 'map-overview.png', caption: 'Die Karte' }])

    await waitFor(() => {
      expect(screen.getByRole('img', { name: 'Die Karte' })).toBeInTheDocument()
    })
    expect(screen.getByText('Die Karte')).toBeInTheDocument()
  })

  it('renders a table with a header row', async () => {
    renderBlocks([
      {
        kind: 'table',
        head: [[{ kind: 'text', value: 'Status' }]],
        rows: [[[{ kind: 'text', value: 'Aktiv' }]]],
      },
    ])

    await waitFor(() => {
      expect(screen.getByRole('columnheader', { name: 'Status' })).toBeInTheDocument()
    })
    expect(screen.getByRole('cell', { name: 'Aktiv' })).toBeInTheDocument()
  })

  it('renders the three link kinds', async () => {
    renderBlocks([
      {
        kind: 'paragraph',
        children: [
          {
            kind: 'link',
            target: { kind: 'external', href: 'https://a.de' },
            children: [{ kind: 'text', value: 'extern' }],
          },
          {
            kind: 'link',
            target: { kind: 'chapter', slug: 'sensors', anchor: 'liste' },
            children: [{ kind: 'text', value: 'kapitel' }],
          },
          {
            kind: 'link',
            target: { kind: 'app', to: '/map' },
            children: [{ kind: 'text', value: 'karte' }],
          },
        ],
      },
    ])

    await waitFor(() => {
      expect(screen.getByRole('link', { name: 'extern' })).toHaveAttribute('href', 'https://a.de')
    })
    expect(screen.getByRole('link', { name: 'kapitel' })).toHaveAttribute(
      'href',
      '/help/sensors#liste',
    )
    expect(screen.getByRole('link', { name: 'karte' })).toHaveAttribute('href', '/map')
  })
})

describe('section anchors', () => {
  it('offers a link to the heading it renders', async () => {
    renderBlocks([{ kind: 'heading', level: 2, text: 'Route festlegen', anchor: 'route' }])

    expect(await screen.findByRole('link', { name: /Link zu diesem Abschnitt/i })).toHaveAttribute(
      'href',
      '#route',
    )
  })

  it('leaves the heading name untouched by the anchor', async () => {
    renderBlocks([{ kind: 'heading', level: 2, text: 'Route festlegen', anchor: 'route' }])

    expect(await screen.findByRole('heading', { name: 'Route festlegen' })).toBeInTheDocument()
  })
})

describe('figures', () => {
  const figure: Block = { kind: 'figure', image: 'dashboard.png', caption: 'Das Dashboard' }

  it('opens the screenshot at full size on demand', async () => {
    const user = userEvent.setup()
    renderBlocks([figure])

    await user.click(await screen.findByRole('button', { name: /vergrößern/i }))

    const dialog = await screen.findByRole('dialog')
    expect(dialog).toBeInTheDocument()
    expect(screen.getAllByAltText('Das Dashboard').length).toBeGreaterThan(1)
  })
})
