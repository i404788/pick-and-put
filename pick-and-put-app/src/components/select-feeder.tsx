import { Cascader } from "antd";
import { useApiContext } from "@/lib/api";
import { useApi } from "@/lib/use-api";

export function SelectFeeder(props: { value?: string; onChange?: (value: string) => void }) {
  const api = useApiContext();
  const { data: feeders, loading } = useApi(() => api.db.feeders.getFeeders.query());

  const options = Object.entries(feeders ?? []).map(([namespace, feeders]) => ({
    value: namespace,
    label: namespace,
    children: Object.entries(feeders!).map(([name, id]) => ({
      label: name,
      value: id,
    })),
  }));

  const cascaderValue =
    !!feeders && props.value
      ? [options.find((o) => o.children.find((c) => c.value === props.value))?.value!, props.value!]
      : undefined;

  return (
    <Cascader
      showSearch
      value={cascaderValue}
      placeholder="Please select feeder"
      onChange={([_namespace, id]) => props.onChange?.(id)}
      options={options}
      loading={loading}
    />
  );
}
