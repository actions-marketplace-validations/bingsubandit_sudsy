FROM debian:12
RUN apt-get update && apt-get install --no-install-recommends -y curl
RUN apt-get install --no-install-recommends -y curl=7.88 wget=1.21
RUN apt-get install -y --no-install-recommends curl
RUN apt-get install --no-install-recommends -qq -y -t stable curl=7.88
RUN apt-get -y install --no-install-recommends foo/stable
RUN apt-get install --no-install-recommends -yq ./a.deb
RUN apt-get install --no-install-recommends --yes \
    curl \
    git
RUN apt-get update

# a blank line or a comment before an instruction does not hide it
RUN apt-get install --no-install-recommends -y curl=7.88
