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
import { assert } from "@/lib/assert";

interface Initial {
	x: number;
	y: number;
}

const RATO = 0.0258;
function fromPxToMm(px: number): number {
	return px * RATO;
}

export default function ConfigureParamPage() {
	const id = useParams().paramId as string;
	const [msg, context] = useMessage();
	const api = useApiContext();

	const [params, $params] = useState<FeederParams>(null!);

	const [feederId, $feederId] = useState<number>(null!);
	const [nozzleId, $nozzleId] = useState<number>();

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
		if (feederId) {
			getInitial();
		}
	}, [feederId]);

	useEffect(() => {
		if (initial) {
			void capture();
		}
	}, [initial, params?.offsetX, params?.offsetY]);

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
		if (!nozzleId) return;
		if (!initial) throw new Error("Initial position not set");

		const x = initial.x + (params.offsetX ?? 0);
		const y = initial.y + (params.offsetY ?? 0);
		const z = 6 + (params.offsetZ ?? 0);

		await api.head_move_to_wait
			.mutate({ x, y, align: { Nozzle: nozzleId } })
			.then(unwrap);

		console.log("Moving nozzle to", z);
		await api.nozzle_move_to
			.mutate({ id: nozzleId, position: z, speed: 25 })
			.then(unwrap);
	});

	useEffect(() => void moveNozzle(), [nozzleId, params]);

	function addOffset(x: number, y: number) {
		if (!initial) return;

		const offsetX = (params.offsetX ?? 0) + x;
		const offsetY = (params.offsetY ?? 0) + y;

		$params((prev) => ({
			...prev,
			offsetX,
			offsetY,
		}));
	}

	const { run: save, running: saving } = useFn(async () => {
		await api.db_feeder_params_put.mutate(params).then(unwrap);
		msg.success("Feeder parameters saved successfully.");
	});

	const { run: test, running: testing } = useFn(async () => {
		assert(nozzleId, "Nozzle ID is required for testing");

		await api.pickup.mutate(nozzleId, {
			from: "feeder",
			paramsId: params.id,
			feederId,
		});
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
						onChange={(value) => $feederId(value)}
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
							onClick={addOffset}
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
							disabled={!nozzleId}
							loading={saving || testing}
							className="flex-1"
							onClick={async () => {
								await save();
								await test();
							}}
						>
							Save & Test
						</Button>

						<Button
							onClick={save}
							loading={saving}
							type="primary"
							className="flex-1"
						>
							Save
						</Button>
					</div>
				</Card>
			</div>

			<div className="grid gap-4 content-start">
				<div className="flex justify-end"></div>
				<Card>
					<Descriptions
						title="Head position offsets"
						extra={
							<Button
								type="link"
								onClick={() =>
									$params({
										...params,
										offsetX: 0,
										offsetY: 0,
									})
								}
							>
								Reset
							</Button>
						}
						column={2}
						items={[
							{ label: "Offset X", children: params.offsetX ?? 0 },
							{ label: "Offset Y", children: params.offsetY ?? 0 },
							{ label: "current X", children: initial.x ?? 0 },
							{ label: "current Y", children: initial.y ?? 0 },
						]}
					/>
				</Card>
				<Card>
					<Descriptions
						title="Nozzle heights offsets"
						extra={
							<Select
								value={nozzleId}
								className="w-[164px]"
								allowClear
								placeholder="Test on nozzle"
								loading={movingNozzle}
								onChange={(e) => $nozzleId(e)}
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
										min={-600}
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

			<div className="bg-[var(--primary)] h-0.5 w-full absolute top-1/2 left-0 pointer-events-none"></div>
			<div className="bg-[var(--primary)] w-0.5 h-full absolute left-1/2 top-0 pointer-events-none"></div>
		</div>
	);
}
