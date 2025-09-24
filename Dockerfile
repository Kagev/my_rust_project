FROM ubuntu:latest
LABEL authors="kagev"

ENTRYPOINT ["top", "-b"]