FROM debian:12
RUN a
RUN b
# a comment between does not matter
RUN c
ENV A=1
RUN d
RUN e && f
RUN g
RUN h $(i)
RUN j
RUN --mount=type=cache,target=/x k
RUN --mount=type=cache,target=/x l
RUN m
RUN ["n", "o"]
RUN ["p"]

SHELL ["/bin/bash", "-o", "pipefail", "-c"]
RUN a | b
RUN a || b
RUN ["a", "b"]
SHELL ["/bin/bash", "-o", "pipefail", "-c"]
RUN a | b
FROM debian:12
SHELL ["/bin/bash", "-o", "pipefail", "-c"]
RUN a | b
RUN apt-get update
RUN apt-get update && apt-get install -y a
RUN apt update
RUN apt-get update && rm -rf /var/lib/apt/lists/*
RUN apt-get update && apt-get install -y a && rm -fr "/var/lib/apt/lists"
RUN --mount=type=cache,target=/var/lib/apt/lists apt-get update
RUN apt-get install -y a
