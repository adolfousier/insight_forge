Lets add postgres to our docker configuration Dockerfile compose.yml so we can store store our page to image conversion at src/data/temp with VISION_PDF_TO_IMG_TTL with value of"7200" meaning 2 hours, from our .env file updating first environment_settings.rs then integrating it with our pdf pages to img conversion so we can back check but also if failes go back to where it was. Slowly but shortly we integrate other ops, lets go step by step 


now lets also integrate postgres 16.9  we already have 'DATABASE_URL="postgresql://insightforgedbmaster:insightforgeapixktos897897JJKHKJH09889024hkkjhkjh@localhost:11112/insight-forge"' setup db environment with user pas and port we will neeed to update our docker configuration 
compose.yml  
Dockerfile  then not only store but also other files we are storing locally would be stored in the postgres db

chromedriver --port=9515

docker-compose build &&
docker tag insight-forge-server:v0.3.2 adolfousier/insight-forge-server:latest &&
docker push adolfousier/insight-forge-server:v0.3.2
docker pull adolfousier/insight-forge-server:v0.3.2

rustc --emit=metadata /Users/itsyourtime/coding/full-stack/neura_insight_forge/server/api/monitor/stream/route.rs

cargo check --package neura_insight_forge --bin neura_insight_forge

add a timer to the vision processing per page and total, per document and ovewrall total processing we want to see how long take each step, including pages failed from what document, at end we want a break down, like here it failed, if we detect this '# Page {}' it probably failed to vision it or and also 'I'm sorry'


its like # Page 1 content goes here # Page 2 etc etc etc, we must ensure it have line breaks before and after separation line for easy detection