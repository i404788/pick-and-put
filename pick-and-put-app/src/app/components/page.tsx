"use client";

import {
  CameraOutlined,
  DeleteOutlined,
  EllipsisOutlined,
  PlusOutlined,
  SlidersOutlined,
  TagOutlined,
} from "@ant-design/icons";
import { Button, Dropdown, Form, Input, List, Modal, Space, Tag } from "antd";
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

export default function ComponentsPage() {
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
            title: "Values",
            dataIndex: "values",
            width: "30%",
            render: (_, comp) => (
              <div className="flex gap-1 flex-wrap">
                {comp.values.map((value) => (
                  <Tag className="m-0! text-xs!" key={value}>
                    {value}
                  </Tag>
                ))}
              </div>
            ),
          },
          {
            title: "Pickup Params",
            dataIndex: "feederParamsId",
            align: "center",
            render: (_, comp) => (
              <div className="flex gap-1 flex-wrap">
                {comp.feederParamsId && <Tag className="m-0! text-xs!">Feeder Params</Tag>}
                {comp.trayParamsId && <Tag className="m-0! text-xs!">Tray Params</Tag>}
              </div>
            ),
          },
        ]}
      />
    </div>
  );
}
