import { Stage, Layer, Rect, Image, Text, Transformer } from "react-konva";
import Konva from "konva";
import { useEffect, useRef, useState } from "react";
import * as R from "remeda";
import { ImageEntry } from "@/bindings";
import { getRawWebP, getWebP, unwrap, useApiContext, useFn } from "@/lib/api";
import { Spin } from "antd";
import { useCaptureArgs } from "./capture-args";
import { fromPxToMm } from "@/lib/from-px-to-mm";

const PLATE_W = 815;
const PLATE_H = 600;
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
		return x;
	},
	y(y: number) {
		return y - HEIGHT;
	},
	width(width: number) {
		return width;
	},
	height(height: number) {
		return height;
	},
};

export function Minimap() {
	const api = useApiContext();
	const stageRef = useRef<Konva.Stage>(null);

	const transformerRef = useRef(null);
	const targetRef = useRef(null);

	const [captured, $captured] = useState<Captured[]>([]);

	const [cArgs, setCArgs] = useCaptureArgs();

	const [target, $target] = useState({
		x: 90,
		y: 180,
		width: 100,
		height: 20,
	});

	const xMm = TO_MM.x(target.x);
	const yMm = TO_MM.y(target.y);

	const { run: captureOnPointer, running: loading } = useFn(async () => {
		const pos = stageRef.current!.getPointerPosition()!;
		const scale = stageRef.current!.scale()!;

		const wMM = fromPxToMm(480, "Left");
		const x = (pos.x - stageRef.current!.x()) / scale.x - wMM / 2;
		const y = (pos.y - stageRef.current!.y()) / scale.y - wMM / 2;

		const xMM = TO_MM.x(x);
		const yMM = TO_MM.y(y);

		const entry = await api.camera.captureXY
			.query({ x: xMM, y: yMM, align: "Center" }, cArgs)
			.then(unwrap);

		const url = await getWebP(entry);
		const image = document.createElement("img");
		image.src = url.toString();

		$captured((prev) => [
			...prev,
			{
				key: Date.now().toString(),
				x,
				y,
				width: wMM,
				height: wMM,
				image,
			},
		]);
	});

	const { run: captureTarget, running: loading2 } = useFn(async () => {
		const entry = await api.camera.captureBig
			.query([xMm, yMm], [xMm + target.width, yMm - target.height], cArgs)
			.then(unwrap);

		const url = await getWebP(entry);
		const image = document.createElement("img");
		image.src = url.toString();

		$captured((prev) => [
			...prev,
			{
				key: Date.now().toString(),
				x: target.x,
				y: target.y,
				width: target.width,
				height: target.height,
				image,
			},
		]);
	});

	useEffect(() => {
		transformerRef.current?.nodes([targetRef.current]);
	}, []);

	const handleWheel = (e) => {
		e.evt.preventDefault();

		const stage = stageRef.current;
		if (!stage) return;

		const oldScale = stage.scaleX();
		const pointer = stage.getPointerPosition()!;

		const mousePointTo = {
			x: (pointer.x - stage.x()) / oldScale,
			y: (pointer.y - stage.y()) / oldScale,
		};

		// how to scale? Zoom in? Or zoom out?
		let direction = e.evt.deltaY > 0 ? 1 : -1;

		// when we zoom on trackpad, e.evt.ctrlKey is true
		// in that case lets revert direction
		if (e.evt.ctrlKey) {
			direction = -direction;
		}

		const scaleBy = 1.05;
		const newScale = R.clamp(
			direction > 0 ? oldScale * scaleBy : oldScale / scaleBy,
			{ min: 1, max: 10 },
		);

		stage.scale({ x: newScale, y: newScale });

		const newPos = {
			x: pointer.x - mousePointTo.x * newScale,
			y: pointer.y - mousePointTo.y * newScale,
		};

		stage.position(newPos);
	};

	return (
		<div style={{ width: WIDTH, height: HEIGHT }}>
			<Spin spinning={loading || loading2}>
				<Stage
					width={WIDTH}
					height={HEIGHT}
					ref={stageRef}
					onWheel={handleWheel}
					draggable
				>
					<Layer>
						<Rect
							name="Background"
							x={0}
							y={0}
							width={WIDTH}
							height={HEIGHT}
							fill="#fafafa"
							onDblClick={captureOnPointer}
						/>

						<Rect
							name="Trays / Waste"
							x={0}
							y={157}
							rotationDeg={0.1}
							width={WIDTH}
							height={137}
							fill="#aaa"
							onDblClick={captureOnPointer}
						/>

						{captured.map((entry) => (
							<Image
								key={entry.key}
								x={entry.x}
								y={entry.y}
								width={entry.width}
								height={entry.height}
								image={entry.image}
								onDblClick={captureOnPointer}
							/>
						))}

						<Text
							name="Capture info"
							x={target.x + 2}
							y={target.y + 1}
							lineHeight={1.3}
							fill="black"
							fontSize={5}
							text={`Place: ${xMm.toFixed(2)}mm x ${yMm.toFixed(2)}mm \nSize  : ${target.width.toFixed(2)}mm x ${target.height.toFixed(2)}mm`}
						/>

						<Rect
							x={target.x}
							y={target.y}
							width={100}
							height={20}
							fill="#0002"
							draggable
							ref={targetRef}
							onDblClick={captureTarget}
							onDragMove={(pos) => {
								$target({
									...target,
									x: pos.target.x(),
									y: pos.target.y(),
								});
							}}
						/>
						<Transformer
							ref={transformerRef}
							rotateEnabled={false}
							boundBoxFunc={(_, newBox) => {
								const scale = stageRef.current!.scale();
								$target({
									...target,
									width: newBox.width / scale.x,
									height: newBox.height / scale.y,
								});

								return newBox;
							}}
						/>
					</Layer>
				</Stage>
			</Spin>
		</div>
	);
}
