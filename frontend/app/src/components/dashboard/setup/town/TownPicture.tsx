import scene from '@/assets/illustrations/szene-giesswagen.png'
import { townColors } from '@green-ecolution/module-kit/components/town/palette'

/**
 * The still scene for browsers without WebGL and while the scene chunk loads.
 * Decorative: the step buttons carry the information.
 */
const TownPicture = () => (
  <div className="overflow-hidden rounded-2xl" style={{ background: townColors.stage }}>
    <img
      src={scene}
      alt=""
      width={1671}
      height={573}
      className="block aspect-[1671/573] h-auto w-full object-cover"
    />
  </div>
)

export default TownPicture
