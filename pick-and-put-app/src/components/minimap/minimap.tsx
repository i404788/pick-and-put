import { Button, Spin } from "antd";
import type Konva from "konva";
import { useRef, useState } from "react";
import { Circle, Group, Image, Layer, Rect, Stage, Text } from "react-konva";
import * as R from "remeda";
import { useApiContext } from "@/lib/api";
import { fromPxToMm } from "@/lib/from-px-to-mm";
import { useApiSub } from "@/lib/use-api-sub";
import { useCaptureArgs } from "../capture-args";
import { MINIMAP_CONSTS, type MinimapApi, type MinimapTarget } from "./use-minimap";

export function Minimap({ minimap }: { minimap: MinimapApi }) {
  const { captureTarget, captureXY, images, clearImages, loading, toMm, toPx } = minimap;
  const api = useApiContext();
  const stageRef = useRef<Konva.Stage>(null);

  const [cArgs, setCArgs] = useCaptureArgs();

  const [box, $box] = useState<MinimapTarget>();
  const [cursor, $cursor] = useState({ xMm: 0, yMm: 0 });
  const wMm = fromPxToMm(480, "Left");

  const getPointerXY = () => {
    const pos = stageRef.current!.getPointerPosition()!;
    const scale = stageRef.current!.scale()!;

    const x = (pos.x - stageRef.current!.x()) / scale.x;
    const y = (pos.y - stageRef.current!.y()) / scale.y;

    const xMm = toMm("x", x);
    const yMm = toMm("y", y);
    return { xMm, yMm };
  };

  const { data } = useApiSub(api.head.subscribePos);
  return (
    <div
      style={{
        width: MINIMAP_CONSTS.WIDTH,
        height: MINIMAP_CONSTS.HEIGHT,
      }}
    >
      <Button
        onClick={clearImages}
        variant="solid"
        color="danger"
      >
        Clear
      </Button>
      <Spin spinning={loading}>
        <Stage
          width={MINIMAP_CONSTS.WIDTH}
          height={MINIMAP_CONSTS.HEIGHT}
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
                return captureXY(xMm, yMm);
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
              width={MINIMAP_CONSTS.WIDTH}
              height={MINIMAP_CONSTS.HEIGHT}
              fill="#fafafa"
            />

            <Circle
              name="Fidcual"
              x={toPx("x", -84.5)}
              y={toPx("y", 518)}
              radius={5}
              fill="#f5f5f5"
              listening={false}
            />

            <Rect
              name="Trays / Waste"
              x={0}
              y={toPx("y", 448)}
              rotation={0.1}
              width={MINIMAP_CONSTS.WIDTH}
              height={137}
              fill="#f5f5f5"
              listening={false}
            />

            <Group
              x={toPx("x", data?.current_x ?? 0)}
              y={toPx("y", data?.current_y ?? 0)}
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
              y={4 + toPx("y", 448)}
              text="Tray / Waste"
            />

            {images.map((entry) => (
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
                x={toPx("x", box.xMm)}
                y={toPx("y", box.yMm)}
                width={box.width}
                height={box.height}
                strokeWidth={0.5}
                stroke="#1677ff"
                fill="#1677ff33"
              />
            ) : (
              <Cursor
                x={toPx("x", cursor.xMm) - wMm / 2}
                y={toPx("y", cursor.yMm) - wMm / 2}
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
