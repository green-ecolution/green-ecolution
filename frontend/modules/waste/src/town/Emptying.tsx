import { useFrame } from '@react-three/fiber'
import { useRef, type RefObject } from 'react'
import { IcosahedronGeometry, type Group } from 'three'
import type {
  TownModuleState,
  TownPartProps,
  TownSite,
} from '@green-ecolution/module-kit/components/town/types'
import { siteGrowth } from '@green-ecolution/module-kit/components/town/growth'
import { heapLevel, rubbish } from './heap'

// The golden angle: no two neighbouring heaps lie the same way round.
const HEAP_TURN = 2.4
// Coarser than the kit's lobe: rubbish should look broken, not round.
const scrap = new IcosahedronGeometry(1, 0)

interface HeapProps {
  site: TownSite
  index: number
  count: number
  state: RefObject<TownModuleState>
  isStatic: boolean
}

function HeapAt({ site, index, count, state, isStatic }: HeapProps) {
  const heap = useRef<Group>(null)
  // The core counts a site as served from the first frame of the stop on, so
  // the heap shrinks from what it was when the vehicle pulled up.
  const dueOnArrival = useRef(1)

  useFrame(() => {
    if (!heap.current) return
    const { grown, site: served, work, due } = state.current
    const serving = !isStatic && served === index
    if (!serving) dueOnArrival.current = due[index] ?? 1
    const full = heapLevel(dueOnArrival.current, work, serving) * siteGrowth(grown, index, count)
    heap.current.visible = full > 0.02
    heap.current.children.forEach((piece, part) => {
      const radius = rubbish[part]?.radius ?? 0
      piece.scale.setScalar(Math.max(0.001, full) * radius)
    })
  })

  return (
    <group
      ref={heap}
      position={[site.at[0], 0, site.at[1]]}
      rotation={[0, index * HEAP_TURN, 0]}
      visible={false}
    >
      {rubbish.map((piece) => (
        <mesh key={piece.at.join()} geometry={scrap} position={piece.at}>
          <meshLambertMaterial color={piece.color} flatShading />
        </mesh>
      ))}
    </group>
  )
}

/** The rubbish piling up on every bin between two rounds, and going as it is emptied. */
export function Emptying({ sites, state, isStatic }: TownPartProps) {
  return (
    <>
      {sites.map((site, index) => (
        <HeapAt
          key={`${site.at[0]},${site.at[1]}`}
          site={site}
          index={index}
          count={sites.length}
          state={state}
          isStatic={isStatic}
        />
      ))}
    </>
  )
}
