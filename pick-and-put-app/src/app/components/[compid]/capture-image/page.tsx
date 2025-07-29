"use client";

import { Button, Card, Image, Select } from "antd";
import { useParams } from "next/navigation";
import { useContext, useState } from "react";
import { ImageRef } from "@/bindings";
import { ApiContext } from "@/components/layouts/context-provider";
import { useApi, useWebP } from "@/lib/api";

export default function ComponentCaptureImage() {
	const compid = useParams().compid as string;
	const api = useContext(ApiContext);

	const { data: component, reload } = useApi(api.db_component_get, compid);

	const { src: oldImg } = useWebP(api, component?.image);

	const [feederId, $feederId] = useState<number>(1);
	const [imageRef, $imageRef] = useState<ImageRef>();
	const { src: newImg } = useWebP(api, imageRef);

	function capture() {
		const camLeft = feederId < 33 || (feederId > 33 && feederId < 51);

		api.head_move_to_wait.mutate({
			align: camLeft ? "CamLeft" : "CamRight",
		});
	}

	return (
		<div className="flex justify-center gap-4">
			{oldImg && (
				<Card title="Old image">
					<Image src={oldImg} alt="Old Image" width={200} height={200} />
				</Card>
			)}

			<Card title={`New image for ${component?.name}`}>
				<div className="grid gap-4">
					<Select
						options={Array.from({ length: 66 }).map((_, i) => ({
							label: ` ${i + 1}`,
							value: i + 1,
						}))}
						prefix="Currently on feeder: "
						onChange={(value) => $feederId(+value)}
						value={$feederId}
					/>
					<div className="flex gap-2">
						<Button type={imageRef ? "default" : "primary"}>
							Capture image
						</Button>
					</div>
				</div>
			</Card>
		</div>
	);
}
