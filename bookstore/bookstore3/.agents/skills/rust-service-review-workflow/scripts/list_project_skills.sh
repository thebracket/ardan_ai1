#!/usr/bin/env bash
set -euo pipefail

repo_root="${1:-$(pwd)}"
skills_dir="${repo_root}/.agents/skills"

if [[ ! -d "${skills_dir}" ]]; then
  skills_dir="${repo_root}/skills"
fi

if [[ ! -d "${skills_dir}" ]]; then
  echo "skills directory not found: ${repo_root}/.agents/skills or ${repo_root}/skills" >&2
  exit 1
fi

find "${skills_dir}" -mindepth 1 -maxdepth 1 -type d | sort | while read -r skill_dir; do
  skill_name="$(basename "${skill_dir}")"
  printf -- "- $%s at %s\n" "${skill_name}" "${skill_dir}"
done
