chromedriver --port=9515

docker-compose build --no-cache
docker tag insight-forge-server:latest adolfousier/insight-forge-server:latest
docker push adolfousier/insight-forge-server:latest
docker pull adolfousier/insight-forge-server:latest
