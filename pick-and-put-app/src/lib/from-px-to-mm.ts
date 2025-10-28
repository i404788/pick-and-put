import { CameraSide } from "@/bindings";
import { Api } from "./api";

let pxUnit: Record<CameraSide, number>;
export async function initPxToMm(api: Api) {
  pxUnit = {
    Back: 0,
    Front: 0,
    Left: 0,
    Right: 0,
  };

  await Promise.all([
    api.pxToMm.query(1, "Back").then((n) => {
      pxUnit.Back = n;
    }),

    api.pxToMm.query(1, "Front").then((n) => {
      pxUnit.Front = n;
    }),

    api.pxToMm.query(1, "Left").then((n) => {
      pxUnit.Left = n;
    }),

    api.pxToMm.query(1, "Right").then((n) => {
      pxUnit.Right = n;
    }),
  ]);
}

export function fromPxToMm(px: number, side: CameraSide) {
  if (!pxUnit[side]) {
    throw new Error(`Px unit for side ${side} is not initialized`);
  }

  return px * pxUnit[side];
}


export function fromMmToPx(mm: number, side: CameraSide) {
  if (!pxUnit[side]) {
    throw new Error(`Px unit for side ${side} is not initialized`);
  }

  return mm / pxUnit[side];
}
