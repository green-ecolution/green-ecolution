import { Component, type ErrorInfo, type ReactNode } from 'react'

interface SectionBoundaryProps {
  fallback: ReactNode
  children: ReactNode
}

interface SectionBoundaryState {
  failed: boolean
}

/**
 * Keeps one failing part of the start page (a browser without WebGL, a
 * throwing module layer) from reaching the route's error component and
 * blanking the whole page.
 */
export class SectionBoundary extends Component<SectionBoundaryProps, SectionBoundaryState> {
  state: SectionBoundaryState = { failed: false }

  static getDerivedStateFromError(): SectionBoundaryState {
    return { failed: true }
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error('Start page part failed:', error, info.componentStack)
  }

  render() {
    return this.state.failed ? this.props.fallback : this.props.children
  }
}
