import { Table } from "antd";
import { useEffect, useState } from "react";
import type { ActiveProgram, APLog } from "@/bindings";
import { ImageEntryComp } from "@/components/image-ref-image";
import { OverlayPcb } from "@/components/overlay-pcb";
import { unwrap, useApiContext } from "@/lib/api";

export function ActiveProgramLogs(props: { active: ActiveProgram }) {
  const api = useApiContext();
  const [logs, $logs] = useState<APLog[]>([]);

  useEffect(() => {
    api.getActiveProgramLogs.query().then(unwrap).then($logs);

    return api.subActiveProgramLogs.subscribe({
      on_data: (logs) => $logs(logs),
    });
  }, []);

  return (
    <Table
      size="small"
      dataSource={logs}
      rowKey="id"
      columns={[
        {
          title: "",
          dataIndex: "image",
          onCell: () => ({ style: { padding: 0 } }),
          render: (_, data: APLog) => <ImageEntryComp className="w-16!" entryId={data.image} />,
          // render: (_, data: APLog) => (
          //   <OverlayPcb nozzleId={1} entryId={data.image} activeProgram={props.active} />
          // ),
        },
        {
          title: "Message",
          dataIndex: "message",
          render: (msg) => <pre className="text-xs">{msg}</pre>,
        },
      ]}
    />
  );
}
