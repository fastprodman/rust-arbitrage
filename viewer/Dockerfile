FROM golang:1.26-alpine AS build
WORKDIR /app

COPY . .
RUN CGO_ENABLED=0 go build -trimpath -o /out/order-book-viewer .

FROM scratch
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=build /out/order-book-viewer /order-book-viewer
USER 65534:65534
ENTRYPOINT ["/order-book-viewer"]
