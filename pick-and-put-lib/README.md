Stolen from https://github.com/IRNAS/irnas-neoden_k1830-tools/tree/master/communication



To wireshark:

```bash
mkfifo /tmp/remote
ssh pickandplace "sudo tcpdump -s 0 -U -n -w - -i eth0 not port 22" > /tmp/remote
```
And open wireshark
```bash
/Applications/Wireshark.app/Contents/MacOS/Wireshark -k -i /tmp/remote
```



# Pressure for the nozzles
0.6 bar