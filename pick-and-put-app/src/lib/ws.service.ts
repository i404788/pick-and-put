import { deserializeMessage, Message } from '@/pnp-lib/pick_and_put_lib';
import { useEffect as ReactUseEffect } from 'react';

const WS_URL = 'ws://192.168.3.168:8000'; // Update this URL as needed

export interface WsServiceEvent {
  type: 'ws-errored' | 'ws-opened' | 'initializing'
}

export class WebSocketService {
  private $websocket: WebSocket | null = null as any;

  private $listenMessage: Array<(msg: Message) => void> = [];
  private $listenInternal: Array<(msg: WsServiceEvent) => void> = [];

  private $internalEvent(event: WsServiceEvent) {
    this.$listenInternal.forEach(on => on(event));
  }
  
  public initialize() {
    this.$internalEvent({ type: 'initializing' })

    this.$websocket = new WebSocket(WS_URL);
    console.info('Initializing WebSocket connection to', WS_URL);

    this.$websocket.binaryType = 'arraybuffer'
    this.$websocket.onmessage = (event) => {
      if (!(event.data instanceof ArrayBuffer)) {
        throw new Error('Expected binary data. Received non-binary data.');
      }
  
      const data = new Uint8Array(event.data);
      const message: Message = deserializeMessage(data);
      this.$listenMessage.forEach(on => on(message));
    };

    this.$websocket.onopen = () => {
      console.info('WebSocket connection established');
      this.$internalEvent({ type: 'ws-opened' })
    };

    this.$websocket.onerror = (error) => {
      console.error('WebSocket error:', error);
      this.$internalEvent({ type: 'ws-errored' })
    };

    this.$websocket.onclose = async () => {
      console.info('WebSocket connection closed, attempting to reconnect in 3s...');
      await new Promise(resolve => setTimeout(resolve, 3000));
      this.initialize();
    };
  }

  public isOpen() {
    return this.$websocket?.OPEN === 1
  }

  public sendUntagged<T extends  { serialize(): Uint8Array<ArrayBufferLike> }>(data: T): void {
    if (this.$websocket?.readyState !== WebSocket.OPEN) {
      throw new Error('WebSocket is not open. Cannot send data.');
    }

    this.$websocket.send(data.serialize());
  }

  public sendRecv<T extends  { serializeTagged(id: number): Uint8Array<ArrayBufferLike> }>(data: T): Promise<Message> {
    const tag = Math.floor(Math.random() * 1000000); // Generate a random tag
    if (this.$websocket?.readyState !== WebSocket.OPEN) {
      throw new Error('WebSocket is not open. Cannot send data.');
    }

    const promise = Promise.withResolvers<Message>();
    const timeout = setTimeout(() => {
      promise.reject(new Error(`Timeout waiting for response with tag ${tag}`));
    }, 5000);
    const unsubscribe = this.listen((msg: Message) => {
      if (msg.tag !== tag) {
        return;
      }

      promise.resolve(msg);
    });

    this.$websocket.send(data.serializeTagged(tag));
    return promise.promise.finally(() => {
      clearTimeout(timeout); 
      unsubscribe(); 
    })
  }

  public listen(on: (msg: Message) => void): () => void {
    this.$listenMessage.push(on);
    return () => {
      this.$listenMessage = this.$listenMessage.filter(listener => listener !== on);
    };
  }
  
  public useEffect(on: (msg: Message) => void) {
    ReactUseEffect(() => {
      const unsubscribe = this.listen(on);
      return unsubscribe;
    })
  }

  public listenInternal(on: (msg: WsServiceEvent) => void): () => void {
    this.$listenInternal.push(on);
    return () => {
      this.$listenInternal = this.$listenInternal.filter(listener => listener !== on);
    };
  }


  public useEffectInternal(on: (msg: WsServiceEvent) => void) {
    ReactUseEffect(() => {
      const unsubscribe = this.listenInternal(on);
      return unsubscribe;
    })
  }
}