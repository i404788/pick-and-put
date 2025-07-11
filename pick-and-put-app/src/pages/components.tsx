import { TestingCamera } from "@/components/pages/testing-camera";
import { TestingConveyor } from "@/components/pages/testing-conveyor";
import { TestingHead } from "@/components/pages/testing-head";
import { TestingNozzles } from "@/components/pages/testing-nozzles";
import { Collapse, CollapseProps } from "antd";
import { useContext, useEffect, useMemo } from "react";
import { CompDbContext, WsContext } from "./_app";

export default function TestingPage() {
	const components = useContext(CompDbContext);

	const items: CollapseProps["items"] = components.ids().map((id) => ({
		key: id,
		label: "This is panel header 1",
		children: <p>Hello</p>,
	}));

	return (
		<div className="grid grid-cols-3 gap-4">
			<Collapse items={items} defaultActiveKey={["1"]} />
		</div>
	);
}
