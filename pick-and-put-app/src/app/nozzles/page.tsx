"use client";

import { EllipsisOutlined, PlusOutlined } from "@ant-design/icons";
import { Avatar, Button, Dropdown, List } from "antd";
import type { ItemType } from "antd/es/menu/interface";
import type { MessageInstance } from "antd/es/message/interface";
import useMessage from "antd/es/message/useMessage";
import React, { useContext } from "react";
import { ApiContext } from "@/components/layouts/context-provider";
import { type Api, useWebP } from "@/lib/api";
import { useApi } from "@/lib/use-api";

function NozzleItem(props: { nozzleId: string; msg: MessageInstance; api: Api }): React.ReactNode {
  const { data: nozzle } = useApi(props.api.db.nozzleDefs.get, props.nozzleId);
  const { src: imageSrc } = useWebP(nozzle?.image);
  const actions: React.ReactNode[] = [];

  const items: ItemType[] = [];

  actions.push(
    <Dropdown menu={{ items }}>
      {/** biome-ignore lint/a11y/useValidAnchor: No we don't */}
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
  const { data: ids } = useApi(api.db.nozzleDefs.ids);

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
