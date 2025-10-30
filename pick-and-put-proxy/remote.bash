set -e

cargo build --release --offline --bin main
ssh pickandplace -- rm ~/pick-and-put/pick-and-put-proxy/main || true
scp ../target/release/main pickandplace:~/pick-and-put/pick-and-put-proxy/main
ssh pickandplace killall main || true
ssh pickandplace "cd ~/pick-and-put/pick-and-put-proxy && ./main run"