"use client";

import { CompDbContext } from "@/components/layouts/context-provider";
import { Component } from "@/pnp-lib/pick_and_put_lib";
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
import { useContext } from "react";

type ComponentForm = {
	id: string;
	name: string;
	remember?: string;
};

export default function TestingPage() {
	const db = useContext(CompDbContext);

	const submit: FormProps<ComponentForm>["onFinish"] = (value) => {
		const component = new Component(value.id, value.name);
		db.put_component(component);
	};

	return (
		<div className="flex justify-center">
			<Card className="max-w-3xl flex-1" title="Create Components">
				<Form
					name="basic"
					labelCol={{ span: 8 }}
					wrapperCol={{ span: 16 }}
					style={{ maxWidth: 600 }}
					initialValues={{ remember: true }}
					autoComplete="off"
					onFinish={submit}
				>
					<FormItem<ComponentForm>
						label="Id"
						name="id"
						rules={[{ required: true }]}
					>
						<Input />
					</FormItem>
					<FormItem<ComponentForm>
						label="Name"
						name="name"
						rules={[{ required: true }]}
					>
						<Input.Password />
					</FormItem>
					<FormItem label={null}>
						<Button type="primary" htmlType="submit">
							Submit
						</Button>
					</FormItem>
				</Form>
			</Card>
		</div>
	);
}
