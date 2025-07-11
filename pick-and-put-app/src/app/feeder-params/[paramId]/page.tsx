"use client";

import { CompDbContext } from "@/components/layouts/context-provider";
import { Component, FeederParams } from "@/pnp-lib/pick_and_put_lib";
import {
	Button,
	Card,
	Collapse,
	type CollapseProps,
	Form,
	FormProps,
	Input,
	Table,
} from "antd";
import FormItem from "antd/es/form/FormItem";
import { useParams } from "next/navigation";
import { useContext } from "react";

type ComponentForm = {
	id: string;
	name: string;
	remember?: string;
};

export default function TestingPage() {
	const db = useContext(CompDbContext);
	const { paramId } = useParams();

	const submit: FormProps<ComponentForm>["onFinish"] = (value) => {
		const component = new FeederParams(value.id);
		db.compPut(component);
	};

	return <div className="flex justify-center">{/*  */}</div>;
}
