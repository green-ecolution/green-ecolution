import { useFrame } from '@react-three/fiber'
import { useRef, type RefObject } from 'react'
import type { Group } from 'three'
import { unitCylinder } from '@green-ecolution/module-kit/components/town/geometry'
import { easeOut, siteGrowth } from '@green-ecolution/module-kit/components/town/growth'
import { townColors } from '@green-ecolution/module-kit/components/town/palette'
import { Pin } from '@green-ecolution/module-kit/components/town/Pin'
import { SignalRings } from '@green-ecolution/module-kit/components/town/SignalRings'
import type {
  TownModuleState,
  TownPartProps,
  TownSite,
} from '@green-ecolution/module-kit/components/town/types'
import { bin, BIN_SCALE, binColors, pinHeight, SENSOR_HEIGHT, sensorOffset } from './bins'
import { HEAP_TOP, sensorTone } from './heap'

interface SiteProps {
  site: TownSite
  index: number
  count: number
  state: RefObject<TownModuleState>
}

function BinAt({ site, index, count, state }: SiteProps) {
  const body = useRef<Group>(null)

  useFrame(() => {
    if (!body.current) return
    const up = easeOut(siteGrowth(state.current.grown, index, count))
    body.current.visible = up > 0.01
    body.current.scale.setScalar(Math.max(0.001, up))
  })

  return (
    <group ref={body} position={[site.at[0], 0, site.at[1]]} visible={false}>
      <mesh
        geometry={unitCylinder}
        position={[0, bin.height / 2, 0]}
        scale={[bin.radius, bin.height, bin.radius]}
      >
        <meshLambertMaterial color={binColors.body} />
      </mesh>
      <mesh
        geometry={unitCylinder}
        position={[0, bin.height + bin.lidHeight / 2, 0]}
        scale={[bin.lidRadius, bin.lidHeight, bin.lidRadius]}
      >
        <meshLambertMaterial color={binColors.lid} />
      </mesh>
    </group>
  )
}

interface SensorProps {
  site: TownSite
  count: number
  state: RefObject<TownModuleState>
  isStatic: boolean
}

/** The fill level sensor on the first bin, with its rings and pin, once the bin stands. */
function FillSensor({ site, count, state, isStatic }: SensorProps) {
  const body = useRef<Group>(null)
  const x = site.at[0] + sensorOffset[0]
  const z = site.at[1] + sensorOffset[1]
  const fitted = () => {
    const { sensor, grown } = state.current
    return Math.min(sensor, siteGrowth(grown, 0, count))
  }

  useFrame(() => {
    if (!body.current) return
    const size = easeOut(fitted())
    body.current.visible = size > 0.01
    body.current.scale.setScalar(Math.max(0.001, size) * BIN_SCALE)
  })

  return (
    <>
      <group
        ref={body}
        position={[x, SENSOR_HEIGHT, z]}
        rotation={[0, Math.PI / 4, 0]}
        visible={false}
      >
        <mesh>
          <boxGeometry args={[0.55, 0.4, 0.2]} />
          <meshLambertMaterial color={binColors.sensor} />
        </mesh>
        <mesh position={[0, 0.06, 0.11]}>
          <boxGeometry args={[0.16, 0.08, 0.04]} />
          <meshBasicMaterial color={townColors.refill} />
        </mesh>
      </group>
      <SignalRings
        at={[site.at[0], bin.height + bin.lidHeight, site.at[1]]}
        isStatic={isStatic}
        strength={() => {
          const fit = fitted()
          return fit > 0.9 ? fit : 0
        }}
      />
      <Pin
        at={site.at}
        height={pinHeight(HEAP_TOP)}
        isStatic={isStatic}
        look={() => {
          const { due, site: served, work } = state.current
          const tone = sensorTone(due[0] ?? 1, served === 0 ? work : null)
          return { tone, shown: fitted() > 0.9, alarm: tone === 'alert' }
        }}
      />
    </>
  )
}

/** A bin at every site of the module, and the fill level sensor on the first. */
export function Bins({ sites, state, isStatic }: TownPartProps) {
  const [first] = sites

  return (
    <>
      {sites.map((site, index) => (
        <BinAt
          key={`${site.at[0]},${site.at[1]}`}
          site={site}
          index={index}
          count={sites.length}
          state={state}
        />
      ))}
      {first && <FillSensor site={first} count={sites.length} state={state} isStatic={isStatic} />}
    </>
  )
}
