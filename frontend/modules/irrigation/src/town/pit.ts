// The pit the trees draw around each of their town sites; the water lands in it.
export const treePit = {
  radius: 1.5,
  kerbWidth: 0.25,
  kerbHeight: 0.18,
  soilHeight: 0.1,
} as const

export const PIT_TOP = treePit.kerbHeight + treePit.soilHeight
