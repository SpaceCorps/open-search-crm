FROM node:24-slim AS build
WORKDIR /app
COPY index.html model.js app.js style.css example.json offline.js ./
RUN node offline.js

FROM nginxinc/nginx-unprivileged:stable-alpine
COPY --from=build /app/.local/index.html /usr/share/nginx/html/index.html
EXPOSE 8080
