"use client";

import { FormProps } from "antd";
import { useParams } from "next/navigation";
import { useContext } from "react";

type ComponentForm = {
	id: string;
	name: string;
	remember?: string;
};

export default function TestingPage() {
	// const api = useContext(ApiContext);
	// const { paramId } = useParams();

	// const submit: FormProps<ComponentForm>["onFinish"] = (value) => {
	// 	const component = new FeederParams(value.id);
	// 	db.compPut(component);
	// };

	return <div className="flex justify-center">{/*  */}</div>;
}
