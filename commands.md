chromedriver --port=9515

docker-compose build --no-cache
docker tag insight-forge-server:latest adolfousier/insight-forge-server:latest
docker push adolfousier/insight-forge-server:latest
docker pull adolfousier/insight-forge-server:latest

rustc --emit=metadata /Users/itsyourtime/coding/full-stack/neura_insight_forge/server/api/monitor/stream/route.rs

cargo check --package neura_insight_forge --bin neura_insight_forge