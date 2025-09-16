import { Empty, Table } from "antd";
import type { RunLog } from "@/bindings";
import { ImageEntryComp } from "@/components/image-ref-image";
import type { Api } from "@/lib/api";
import { useApiSub } from "@/lib/use-api-sub";

export function ActiveRunLogs({ api }: { api: Api }) {
  const { data: logs } = useApiSub(api.activeRun.subLogs);

  return (
    <Table<RunLog>
      size="small"
      dataSource={logs}
      rowKey="id"
      locale={{
        emptyText: (
          <Empty
            className="my-12"
            description="No logs to display yet"
          />
        ),
      }}
      columns={[
        {
          title: "",
          dataIndex: "image",
          onCell: () => ({ style: { padding: 0 } }),
          render: (_, data) => (
            <ImageEntryComp
              className="w-16!"
              entryId={data.image}
            />
          ),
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
