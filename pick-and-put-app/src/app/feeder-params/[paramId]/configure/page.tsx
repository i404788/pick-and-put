"use client";

import { CameraFilled } from "@ant-design/icons";
import {
	Button,
	Card,
	Checkbox,
	Descriptions,
	Image,
	Input,
	InputNumber,
	Select,
	Spin,
} from "antd";
import useMessage from "antd/es/message/useMessage";
import { useParams } from "next/navigation";
import { MouseEvent, useEffect, useState } from "react";
import { CameraSide, FeederParams } from "@/bindings";
import {
	CaptureArgsController,
	useCaptureArgs,
} from "@/components/capture-args";
import { getWebP, unwrap, useApiContext, useFn } from "@/lib/api";

interface Initial {
	x: number;
	y: number;
}

const RATO = 0.0258;
function fromPxToMm(px: number): number {
	return px * RATO;
}
function debounce(func, wait, immediate) {
	var timeout;
	return function () {
		var context = this,
			args = arguments;
		clearTimeout(timeout);
		if (immediate && !timeout) func.apply(context, args);
		timeout = setTimeout(function () {
			timeout = null;
			if (!immediate) func.apply(context, args);
		}, wait);
	};
}

export default function ConfigureParamPage() {
	const id = useParams().paramId as string;
	const [msg, context] = useMessage();
	const api = useApiContext();

	const [params, $params] = useState<FeederParams>(null!);
	const [feederId, $feederId] = useState<number>(1);
	const [testNozzle, $testNozzle] = useState<number>();

	const {
		result: initial,
		run: getInitial,
		running: gettingInitialXY,
	} = useFn(async (): Promise<Initial> => {
		const params = await api.db_feeder_params_get.query(id).then(unwrap);
		$params(params);

		const [x, y] = await api.find_feeder_xy.mutate(feederId).then(unwrap);

		return { x, y };
	});

	useEffect(() => {
		if (initial) {
			void capture();
		}
	}, [initial]);

	const [captureArgs, $captureArgs] = useCaptureArgs();
	const {
		run: capture,
		result: imageSrc,
		running: capturing,
	} = useFn(async () => {
		const isCamLeft = feederId < 15 || (feederId > 33 && feederId < 51);
		if (!initial) throw new Error("Initial position not set");

		const x = initial.x + (params.offsetX ?? 0);
		const y = initial.y + (params.offsetY ?? 0);

		await api.head_move_to_wait
			.mutate({ x, y, align: isCamLeft ? "CamLeft" : "CamRight" })
			.then(unwrap);

		const ref = await api.camera_capture
			.query({ ...captureArgs, side: isCamLeft ? "Left" : "Right" })
			.then(unwrap);

		const blob = await getWebP(api, ref);
		return URL.createObjectURL(blob);
	});

	const { run: moveNozzle, running: movingNozzle } = useFn(async () => {
		if (!testNozzle) return;
		if (!initial) throw new Error("Initial position not set");

		const x = initial.x + (params.offsetX ?? 0);
		const y = initial.y + (params.offsetY ?? 0);
		const z = 6 + (params.offsetZ ?? 0);

		await api.head_move_to_wait
			.mutate({ x, y, align: { Nozzle: testNozzle } })
			.then(unwrap);

		console.log("Moving nozzle to", z);
		await api.nozzle_move_to
			.mutate({ id: testNozzle, position: z })
			.then(unwrap);
	});

	useEffect(() => void moveNozzle(), [testNozzle, params]);

	function registerOffset(x: number, y: number) {
		if (!initial) return;

		const offsetX = (params.offsetX ?? 0) + x;
		const offsetY = (params.offsetY ?? 0) + y;

		$params((prev) => ({
			...prev,
			offsetX,
			offsetY,
		}));

		capture();
	}

	const { run: save, running: saving } = useFn(async () => {
		await api.db_feeder_params_put.mutate(params).then(unwrap);
		msg.success("Feeder parameters saved successfully.");
	});

	if (!initial)
		return (
			<Spin
				spinning={gettingInitialXY}
				tip="Loading initial feeder position..."
			>
				<Card title="Choose Feeder" className="w-[400px]">
					<p className="mb-4">Select a feeder to configure its parameters.</p>

					<Select
						loading={gettingInitialXY}
						onChange={(value) => {
							$feederId(value);
							getInitial();
						}}
						style={{ width: "100%" }}
						placeholder="Select a feeder"
						options={[...Array(64).keys()].map((i) => ({
							label: `Feeder ${i + 1}`,
							value: i + 1,
						}))}
					/>
				</Card>
			</Spin>
		);

	return (
		<div className="grid grid-cols-[auto_1fr] gap-4">
			<div className="w-[364px] aspect-square gap-2 flex flex-col">
				{context}

				<Card
					loading={capturing}
					cover={
						<CrossedImage
							src={imageSrc}
							loading={capturing}
							onClick={registerOffset}
						/>
					}
				>
					<CaptureArgsController args={captureArgs} onChange={$captureArgs} />
					<div className="mt-4 flex gap-2">
						<Button
							onClick={capture}
							loading={capturing}
							icon={<CameraFilled />}
							className="px-6!"
						/>
						<Button
							onClick={save}
							loading={saving}
							type="primary"
							className="flex-1"
						>
							Save Parameters
						</Button>
					</div>
				</Card>
			</div>

			<div className="grid gap-4 content-start">
				<div className="flex justify-end"></div>
				<Card>
					<Descriptions
						title="Head position offsets"
						items={[
							{ label: "X", children: params.offsetX ?? 0 },
							{ label: "Y", children: params.offsetY ?? 0 },
						]}
					/>
				</Card>
				<Card>
					<Descriptions
						title="Nozzle heights offsets"
						extra={
							<Select
								value={testNozzle}
								className="w-[164px]"
								allowClear
								placeholder="Test on nozzle"
								loading={movingNozzle}
								onChange={(e) => $testNozzle(e)}
								options={Array.from({ length: 8 }, (_, i) => ({
									label: `Nozzle ${i + 1}`,
									value: i + 1,
								}))}
							>
								Movement to value
							</Select>
						}
						items={[
							{
								label: "Z",
								children: (
									<InputNumber
										size="small"
										value={params.offsetZ ?? 0}
										min={-100}
										max={2000}
										step={20}
										onChange={(val) =>
											$params({ ...params, offsetZ: val ?? 0 })
										}
									/>
								),
							},
						]}
					/>
				</Card>
			</div>
		</div>
	);
}

export function CrossedImage(props: {
	src?: string;
	loading?: boolean;
	onClick?: (x: number, y: number, e: MouseEvent) => void;
}) {
	if (!props.src) return null;

	return (
		<div className="relative w-full h-full">
			{/** biome-ignore lint/performance/noImgElement: We need the onClick event. */}
			{/** biome-ignore lint/a11y/useKeyWithClickEvents: No need for a11y */}
			<img
				src={props.src}
				alt="The captured nozzle"
				style={{ objectFit: "contain" }}
				className="w-full h-full"
				onClick={(e) => {
					if (props.onClick) {
						const target = e.currentTarget as HTMLImageElement;
						const rect = target.getBoundingClientRect();
						const x = -fromPxToMm(e.clientX - rect.left - target.width / 2);
						const y = fromPxToMm(e.clientY - rect.top - target.height / 2);

						props.onClick(x, y, e);
					}
				}}
			/>

			<div className="bg-[var(--primary)] h-0.5 w-full absolute top-1/2 left-0"></div>
			<div className="bg-[var(--primary)] w-0.5 h-full absolute left-1/2 top-0"></div>
		</div>
	);
}
