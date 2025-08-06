"use client";

import {
  CameraOutlined,
  DeleteOutlined,
  EllipsisOutlined,
  PlusOutlined,
  SlidersOutlined,
  TagOutlined,
} from "@ant-design/icons";
import { Button, Dropdown, Form, Input, List, Modal, Space } from "antd";
import FormItem from "antd/es/form/FormItem";
import type { ItemType } from "antd/es/menu/interface";
import type { MessageInstance } from "antd/es/message/interface";
import useMessage from "antd/es/message/useMessage";
import Link from "next/link";
import { useRouter } from "next/navigation";
import React, { useContext, useState } from "react";
import type { Component } from "@/bindings";
import { DatabaseTable } from "@/components/db-table";
import { ApiContext } from "@/components/layouts/context-provider";
import { type Api, unwrap } from "@/lib/api";
import { useApi } from "@/lib/use-api";

const IconText = ({ icon, text }: { icon: React.FC; text: string }) => (
  <Space>
    {React.createElement(icon)}
    {text}
  </Space>
);

function ComponentItem(props: {
  compId: string;
  api: Api;
  msg: MessageInstance;
  reload: () => Promise<void>;
}): React.ReactNode {
  const { api, msg } = props;
  const router = useRouter();
  const actions: React.ReactNode[] = [];
  const { data: item, error } = useApi(api.db.components.get, props.compId);

  if (error) {
    return <div>Error loading component: {error.kind}</div>;
  }

  if (!item) {
    return null;
  }

  const items: ItemType[] = [
    {
      key: "image",
      label: "Image",
      icon: <CameraOutlined />,
      onClick: async () => {
        router.push(`/components/${item.id}/capture-image`);
      },
    },
    {
      key: "remove",
      label: "Remove",
      icon: <DeleteOutlined />,
      onClick: async () => {
        await api.db_component_remove.mutate(item.id).then(unwrap);
        await props.reload();
        msg.success(`Removed component ${item.name}`);
      },
    },
  ];

  if (item.value) {
    actions.push(<IconText key="value" icon={TagOutlined} text={item.value} />);
  }

  if (item.feederParamId) {
    actions.push(
      <Link href={`/feeder-params/${item.feederParamId}`} key="params">
        <IconText key="params-present" icon={SlidersOutlined} text="Feeder Params" />
      </Link>,
    );
  } else {
    items.unshift({
      key: "params",
      label: "Create Feeder Params",
      icon: <SlidersOutlined />,
      disabled: !!item?.feederParamId,
      onClick: async () => {
        const id = self.crypto.randomUUID();
        await api.db_feeder_params_put.mutate({ id }).then(unwrap);
        await api.db_component_put.mutate({ ...item, feederParamId: id }).then(unwrap);

        msg.success(`Created & Connected feeder params`);
        router.push(`/feeder-params/${id}`);
      },
    });
  }

  actions.push(
    <Dropdown menu={{ items }}>
      <a className="flex content-center gap-2" href="#">
        Actions
        <EllipsisOutlined className="mt-1" />
      </a>
    </Dropdown>,
  );

  return (
    <List.Item
      key={item.id}
      actions={actions}
      onClick={() => router.push(`/components/${item.id}`)}
    >
      <List.Item.Meta title={item.name} description={item.description} />
    </List.Item>
  );
}

export default function TestingPage() {
  const router = useRouter();
  const [msg, Ctx] = useMessage();
  const api = useContext(ApiContext);
  const { data: components, reload } = useApi(async () => {
    const ids = await api.db.components.ids.query().then(unwrap);
    return Promise.all(ids.map((id) => api.db.components.get.query(id).then(unwrap)));
  });

  return (
    <div>
      {Ctx}

      <DatabaseTable
        title="Components"
        data={components}
        className="w-4xl"
        onEdit={(id) => router.push(`/components/${id}`)}
        columns={[
          {
            title: "Name",
            dataIndex: "name",
            key: "name",
          },
          {
            title: "Name",
            dataIndex: "feederParamId",
            render: (id) =>
              id ? (
                <Link href={`/feeder-params/${id}`}>FeederParam</Link>
              ) : (
                <Button type="link">Create</Button>
              ),
          },
        ]}
      />
    </div>
  );
}

function ComponentCreateModal(props: { api: Api; msg: MessageInstance }) {
  const [modal, $modal] = useState(false);
  const [comp, $comp] = useState<Component>(null!);

  function openModal() {
    $comp({
      id: self.crypto.randomUUID(),
      name: "",
      description: "",
    });

    $modal(true);
  }

  function submitModal() {
    if (!comp) return props.msg.error("No component data to submit");

    props.api.db_component_put.mutate({
      id: comp.id,
      name: comp.name,
      description: comp.description,
    });
  }

  return (
    <>
      <Button type="primary" icon={<PlusOutlined />} onClick={openModal}>
        Quick create
      </Button>

      <Modal
        title="Basic Modal"
        closable={{ "aria-label": "Custom Close Button" }}
        open={modal}
        onOk={submitModal}
      >
        <Form layout="vertical" labelCol={{ span: 6 }} wrapperCol={{ span: 18 }}>
          <FormItem label="Name">
            <Input value={comp?.name} onChange={(e) => $comp({ ...comp, name: e.target.value })} />
          </FormItem>
          <FormItem label="Description">
            <Input.TextArea
              value={comp?.description}
              onChange={(e) => $comp({ ...comp, description: e.target.value })}
            />
          </FormItem>
        </Form>
      </Modal>
    </>
  );
}
