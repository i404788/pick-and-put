"use client";
import { WsContext } from "@/components/layouts/context-provider";
import { TestingCamera } from "@/components/pages/testing-camera";
import { TestingConveyor } from "@/components/pages/testing-conveyor";
import { TestingHead } from "@/components/pages/testing-head";
import { TestingNozzles } from "@/components/pages/testing-nozzles";
import { useContext } from "react";

export default function TestingPage() {
	const ws = useContext(WsContext);

	ws.useEffect((msg) => {
		console.log("Received message:", msg);
	});

	return (
		<div className="grid gi xl:grid-cols-3 grid-cols-2 gap-4">
			<TestingHead ws={ws} />
			<TestingNozzles ws={ws} />
			<TestingCamera ws={ws} />
			<TestingConveyor ws={ws} />
		</div>
	);
}
