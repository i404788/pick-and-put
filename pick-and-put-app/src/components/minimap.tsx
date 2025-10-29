import { Button, Spin } from "antd";
import Konva from "konva";
import { useEffect, useRef, useState } from "react";
import { Circle, Group, Image, Layer, Rect, Stage, Text, Transformer } from "react-konva";
import * as R from "remeda";
import { ImageEntry } from "@/bindings";
import { getRawWebP, getWebP, unwrap, useApiContext, useFn } from "@/lib/api";
import { fromPxToMm } from "@/lib/from-px-to-mm";
import { useApiSub } from "@/lib/use-api-sub";
import { useCaptureArgs } from "./capture-args";

const PLATE_W = 815;
const PLATE_H = 525;
const OFFSET_X = -100;

const WIDTH = PLATE_W;
const HEIGHT = PLATE_H;

interface Captured {
  key: string;
  x: number;
  y: number;
  width: number;
  height: number;
  image: HTMLImageElement;
}

const TO_MM = {
  x(x: number) {
    return OFFSET_X + x;
  },
  y(y: number) {
    return HEIGHT - y;
  },
};

const TO_PX = {
  x(x: number) {
    return x - OFFSET_X;
  },
  y(y: number) {
    return HEIGHT - y;
  },
};

interface BigTarget {
  xMm: number;
  yMm: number;
  width: number;
  height: number;
}

export function Minimap() {
  const api = useApiContext();
  const stageRef = useRef<Konva.Stage>(null);

  const transformerRef = useRef(null);
  const targetRef = useRef(null);

  const [captured, $captured] = useState<Captured[]>([]);
  const [cArgs, setCArgs] = useCaptureArgs();

  const [box, $box] = useState<BigTarget>();
  const [cursor, $cursor] = useState({ xMm: 0, yMm: 0 });
  const wMm = fromPxToMm(480, "Left");

  const { run: captureOnPointer, running: loading } = useFn(async (xMm: number, yMm: number) => {
    const entry = await api.camera.captureXY
      .query({ x: xMm, y: yMm, align: "Center" }, cArgs)
      .then(unwrap);

    const url = await getWebP(entry);
    const image = document.createElement("img");
    image.src = url.toString();

    $captured((prev) => [
      ...prev,
      {
        key: Date.now().toString(),
        x: TO_PX.x(xMm) - wMm / 2,
        y: TO_PX.y(yMm) - wMm / 2,
        width: wMm,
        height: wMm,
        image,
      },
    ]);
  });

  const getPointerXY = () => {
    const pos = stageRef.current!.getPointerPosition()!;
    const scale = stageRef.current!.scale()!;

    const x = (pos.x - stageRef.current!.x()) / scale.x;
    const y = (pos.y - stageRef.current!.y()) / scale.y;

    const xMm = TO_MM.x(x);
    const yMm = TO_MM.y(y);
    return { xMm, yMm };
  };

  const { run: captureTarget, running: loading2 } = useFn(async (target: BigTarget) => {
    const entry = await api.camera.captureBig
      .query(target.xMm, target.yMm, target.width, target.height, cArgs)
      .then(unwrap);

    const url = await getWebP(entry);
    const image = document.createElement("img");
    image.src = url.toString();

    $captured((prev) => [
      ...prev,
      {
        key: Date.now().toString(),
        x: TO_PX.x(target.xMm),
        y: TO_PX.y(target.yMm),
        width: target.width,
        height: target.height,
        image,
      },
    ]);
  });

  useEffect(() => {
    transformerRef.current?.nodes([targetRef.current]);
  }, []);

  const { data } = useApiSub(api.head.subscribePos);
  return (
    <div style={{ width: WIDTH, height: HEIGHT }}>
      <Button
        onClick={() => $captured([])}
        variant="solid"
        color="danger"
      >
        Clear
      </Button>
      <Spin spinning={loading || loading2}>
        <Stage
          width={WIDTH}
          height={HEIGHT}
          ref={stageRef}
          onWheel={({ evt: e }) => {
            e.preventDefault();
            e.stopPropagation();

            const stage = stageRef.current;
            if (!stage) return;

            const oldScale = stage.scaleX();
            const pointer = stage.getPointerPosition()!;
            if (e.ctrlKey) {
              const mousePointTo = {
                x: (pointer.x - stage.x()) / oldScale,
                y: (pointer.y - stage.y()) / oldScale,
              };

              // how to scale? Zoom in? Or zoom out?
              let direction = e.deltaY > 0 ? 1 : -1;

              // when we zoom on trackpad, e.evt.ctrlKey is true
              // in that case lets revert direction
              if (e.ctrlKey) {
                direction = -direction;
              }

              const scaleBy = 1.05;
              const newScale = R.clamp(direction > 0 ? oldScale * scaleBy : oldScale / scaleBy, {
                min: 1,
                max: 20,
              });

              stage.scale({ x: newScale, y: newScale });

              const newPos = {
                x: pointer.x - mousePointTo.x * newScale,
                y: pointer.y - mousePointTo.y * newScale,
              };

              stage.position(newPos);
            } else if (e.shiftKey) {
              stage.position({
                x: stage.x() - e.deltaY,
                y: stage.y() - e.deltaX,
              });
            } else {
              stage.position({
                x: stage.x() + e.deltaX,
                y: stage.y() + e.deltaY,
              });
            }
          }}
        >
          <Layer
            onMouseDown={() => {
              const { xMm, yMm } = getPointerXY();
              $box({
                xMm: xMm,
                yMm: yMm,
                width: 0,
                height: 0,
              });
            }}
            onMouseMove={() => {
              const stage = stageRef.current;
              if (!stage) return;
              const { xMm, yMm } = getPointerXY();
              $cursor({ xMm, yMm });

              if (!box) return;
              $box({
                ...box,
                width: xMm - box.xMm,
                height: box.yMm - yMm,
              });
            }}
            onMouseUp={() => {
              if (!box) return;
              $box(undefined);

              if (Math.abs(box.width) <= wMm && Math.abs(box.height) <= wMm) {
                const { xMm, yMm } = getPointerXY();
                return captureOnPointer(xMm, yMm);
              }

              const xMm = box.width >= 0 ? box.xMm : box.xMm + box.width;
              const yMm = box.height >= 0 ? box.yMm : box.yMm + box.height;

              captureTarget({
                xMm,
                yMm,
                width: Math.abs(box.width),
                height: Math.abs(box.height),
              });
            }}
          >
            <Rect
              name="Background"
              x={0}
              y={0}
              width={WIDTH}
              height={HEIGHT}
              fill="#fafafa"
            />

            <Circle
              name="Fidcual"
              x={TO_PX.x(-84.5)}
              y={TO_PX.y(518)}
              radius={5}
              fill="#f5f5f5"
              listening={false}
            />

            <Rect
              name="Trays / Waste"
              x={0}
              y={TO_PX.y(448)}
              rotation={0.1}
              width={WIDTH}
              height={137}
              fill="#f5f5f5"
              listening={false}
            />

            <Group
              x={TO_PX.x(data?.current_x ?? 0)}
              y={TO_PX.y(data?.current_y ?? 0)}
            >
              <Rect
                x={-118.5}
                y={-2.5}
                width={118.5 * 2}
                height={5}
                fill="#91caff"
                cornerRadius={5}
              />
              <Rect
                x={-40}
                y={-10}
                width={80}
                height={20}
                fill="#91caff"
                cornerRadius={5}
              />
            </Group>

            <Text
              x={6}
              y={4 + TO_PX.y(448)}
              text="Tray / Waste"
            />

            {captured.map((entry) => (
              <Image
                listening={false}
                key={entry.key}
                x={entry.x}
                y={entry.y}
                width={entry.width}
                height={entry.height}
                image={entry.image}
              />
            ))}

            {box ? (
              <Rect
                x={TO_PX.x(box.xMm)}
                y={TO_PX.y(box.yMm)}
                width={box.width}
                height={box.height}
                strokeWidth={0.5}
                stroke="#1677ff"
                fill="#1677ff33"
              />
            ) : (
              <Cursor
                x={TO_PX.x(cursor.xMm) - wMm / 2}
                y={TO_PX.y(cursor.yMm) - wMm / 2}
                wMm={wMm}
              />
            )}
          </Layer>
        </Stage>
      </Spin>
    </div>
  );
}

function Cursor({ x, y, wMm }: { x: number; y: number; wMm: number }) {
  const thicc = 0.5;
  const wide = 2.5;

  return (
    <Group
      x={x}
      y={y}
      width={wMm}
      height={wMm}
      stroke="#1677ff"
      fill="#1677ff33"
    >
      {/* Top left */}
      <Rect
        x={0}
        y={0}
        width={wide}
        height={thicc}
        fill="#1677ff"
      />
      <Rect
        x={0}
        y={0}
        width={thicc}
        height={wide}
        fill="#1677ff"
      />
      {/* Top right */}
      <Rect
        x={wMm - wide}
        y={0}
        width={wide}
        height={thicc}
        fill="#1677ff"
      />
      <Rect
        x={wMm - thicc}
        y={0}
        width={thicc}
        height={wide}
        fill="#1677ff"
      />
      {/* Bottom left */}
      <Rect
        x={0}
        y={wMm - thicc}
        width={wide}
        height={thicc}
        fill="#1677ff"
      />
      <Rect
        x={0}
        y={wMm - wide}
        width={thicc}
        height={wide}
        fill="#1677ff"
      />
      {/* Bottom right */}
      <Rect
        x={wMm - wide}
        y={wMm - thicc}
        width={wide}
        height={thicc}
        fill="#1677ff"
      />
      <Rect
        x={wMm - thicc}
        y={wMm - wide}
        width={thicc}
        height={wide}
        fill="#1677ff"
      />
    </Group>
  );
}
