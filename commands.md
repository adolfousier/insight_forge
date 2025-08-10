Lets add postgres to our docker configuration Dockerfile compose.yml so we can store store our page to image conversion at src/data/temp with VISION_PDF_TO_IMG_TTL with value of"7200" meaning 2 hours, from our .env file updating first environment_settings.rs then integrating it with our pdf pages to img conversion so we can back check but also if failes go back to where it was. Slowly but shortly we integrate other ops, lets go step by step 

chromedriver --port=9515

docker-compose build &&
docker tag insight-forge-server:v0.3.2 adolfousier/insight-forge-server:latest &&
docker push adolfousier/insight-forge-server:v0.3.2
docker pull adolfousier/insight-forge-server:v0.3.2

rustc --emit=metadata /Users/itsyourtime/coding/full-stack/neura_insight_forge/server/api/monitor/stream/route.rs

cargo check --package neura_insight_forge --bin neura_insight_forge

add a timer to the vision processing per page and total, per document and ovewrall total processing we want to see how long take each step, including pages failed from what document, at end we want a break down, like here it failed, if we detect this '# Page {}' it probably failed to vision it or and also 'I'm sorry'

2025-08-09T05:48:10.113848976+01:00 - INFO - neura_insight_forge::handlers::vision_client - Stream response received for page 48
2025-08-09T05:48:10.137022926+01:00 - INFO - neura_insight_forge::utils::thinking_tag_remover - Found 1 thinking tag(s) to remove
2025-08-09T05:48:10.142762532+01:00 - INFO - neura_insight_forge::utils::thinking_tag_remover - Content cleaned: 1420 -> 420 characters (1000 removed)
2025-08-09T05:48:10.142939005+01:00 - INFO - neura_insight_forge::handlers::vision_client - Page 48 streaming content after cleaning: # Page {}

I'm sorry, but I cannot extract content from the provided PDF page or image as I don't have access to external files or visual information. My capabilities are limited to text-based interac
2025-08-09T05:48:10.143012092+01:00 - INFO - neura_insight_forge::handlers::vision_client - Successfully processed streaming page 48 (1420 characters, 420 after cleaning)
2025-08-09T05:48:10.143091384+01:00 - INFO - neura_insight_forge::handlers::scraper - Successfully processed page 48


# Page 1

vision respnse here

---

# Page 2

vision respnse here

---

# Page 3

vision respnse here

---


its like # Page 1 content goes here # Page 2 etc etc etc, we must ensure it have line breaks before and after separation line for easy detection