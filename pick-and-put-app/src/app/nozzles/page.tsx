"use client";

import { EllipsisOutlined, PlusOutlined } from "@ant-design/icons";
import { Avatar, Button, Dropdown, List, Space } from "antd";
import type { ItemType } from "antd/es/menu/interface";
import type { MessageInstance } from "antd/es/message/interface";
import useMessage from "antd/es/message/useMessage";
import { useRouter } from "next/navigation";
import React, { useContext } from "react";
import { ApiContext } from "@/components/layouts/context-provider";
import { type Api, useApi, useWebP } from "@/lib/api";

const IconText = ({ icon, text }: { icon: React.FC; text: string }) => (
  <Space>
    {React.createElement(icon)}
    {text}
  </Space>
);

function NozzleItem(props: { nozzleId: string; msg: MessageInstance; api: Api }): React.ReactNode {
  const router = useRouter();
  const { nozzleId, api, msg } = props;
  const { data: nozzle } = useApi(() => api.db.nozzleDefs.get.query(nozzleId));
  const { src: imageSrc } = useWebP(api, nozzle?.image);
  const actions: React.ReactNode[] = [];

  const items: ItemType[] = [];

  actions.push(
    <Dropdown menu={{ items }}>
      <a className="flex content-center gap-2" href="#">
        Actions
        <EllipsisOutlined className="mt-1" />
      </a>
    </Dropdown>,
  );

  if (!nozzle) {
    return "loading";
  }

  return (
    <List.Item key={nozzle.id} actions={actions}>
      <List.Item.Meta
        avatar={<Avatar size="large" src={imageSrc} />}
        title={nozzle.id}
        description={nozzle.name}
      />
    </List.Item>
  );
}

export default function NozzlesPage() {
  const [msg, ConsumeContext] = useMessage();
  const api = useContext(ApiContext);
  const { data: ids } = useApi(() => api.db.nozzleDefs.ids.query());

  return (
    <div className="grid max-w-6xl mx-auto">
      {ConsumeContext}

      <div className="flex justify-end">
        <Button type="primary" href="/nozzles/create" icon={<PlusOutlined />}>
          Create
        </Button>
      </div>

      <List
        dataSource={ids}
        pagination={false}
        size="large"
        itemLayout="vertical"
        renderItem={(id) => <NozzleItem nozzleId={id} api={api} msg={msg} />}
      />
    </div>
  );
}
