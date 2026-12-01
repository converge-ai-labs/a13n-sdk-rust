#!/usr/bin/env bash
set -euo pipefail

project=$(sed -nE 's/^sdk-env: project (a13n-sdk-[0-9a-f]{32})$/\1/p' "$1")
if [[ ! "$project" =~ ^a13n-sdk-[0-9a-f]{32}$ ]]; then
  echo 'Expected exactly one Compose project in the runner log' >&2
  exit 1
fi

selector="label=com.docker.compose.project=$project"
containers=$(docker container ls --all --quiet --filter "$selector")
volumes=$(docker volume ls --quiet --filter "$selector")
networks=$(docker network ls --quiet --filter "$selector")
if [[ -n "$containers$volumes$networks" ]]; then
  echo "Compose resources remain for $project" >&2
  exit 1
fi
printf '%s: 0 containers, 0 volumes, 0 networks\n' "$project"
