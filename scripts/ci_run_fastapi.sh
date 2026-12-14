#!/bin/bash

project_name="My Project"
project_slug=""
source_dir=""
project_description="Test Project"
creator="Arthur Dent"
creator_email="arthur@heartofgold.com"
license="1"
fastapi_project="1"
copyright_year=""
version=""
python_version=""
min_python_version=""
gha_versions=""
application=""
project_manager="1"

# Check for user provided project manager input
if [ $# -gt 1 ]; then
  if [ $2 -lt 1 ] || [ $2 -gt 3 ]; then
    echo "Invalid project_manager value"
    exit 1
  else
    project_manager=$2
  fi
fi

# Check for user provided application input
if [ $# -gt 0 ]; then
  if [ $1 = "fastapi" ] ; then
    fastapi_project="1"
    application="1"
  elif [ $1 = "application" ]; then
    fastapi_project="2"
    application="1"
  elif [ $1 = "lib" ]; then
    fastapi_project="2"
    application="2"
  else
    echo "Invalid application value"
    exit 1
  fi
fi

# database_manager=""
max_line_length=""
use_dependabot=""
use_continuous_deployment=""
use_release_drafter=""
pyo3_python_manager=""
type_checker=""

# Check for user provided pyo3_python_manager input
if [ $# -gt 2 ]; then
  if [ $3 -lt 1 ] || [ $3 -gt 2 ]; then
    echo "Invalid pyo3_python_manager value"
    exit 1
  else
    pyo3_python_manager=$3
  fi
fi

if [[ $project_manager -eq 2 ]]; then
  if [ "$fastapi_project" = "1" ]; then
    ./target/release/python-project create << EOF
$project_name
$project_slug
$source_dir
$project_description
$creator
$creator_email
$license
$copyright_year
$version
$fastapi_project
$python_version
$min_python_version
$gha_versions
$project_manager
$pyo3_python_manager
$type_checker
$max_line_length
$use_dependabot
$use_continuous_deployment
$use_release_drafter
EOF
  else
    ./target/release/python-project create << EOF
$project_name
$project_slug
$source_dir
$project_description
$creator
$creator_email
$license
$copyright_year
$version
$fastapi_project
$python_version
$min_python_version
$gha_versions
$project_manager
$pyo3_python_manager
$type_checker
$application
$is_async_project
$max_line_length
$use_dependabot
$use_continuous_deployment
$use_release_drafter
EOF
  fi
else
  if [ "$fastapi_project" = "1" ]; then
    ./target/release/python-project create << EOF
$project_name
$project_slug
$source_dir
$project_description
$creator
$creator_email
$license
$copyright_year
$version
$fastapi_project
$python_version
$min_python_version
$gha_versions
$project_manager
$type_checker
$max_line_length
$use_dependabot
$use_continuous_deployment
$use_release_drafter
EOF
  else
    ./target/release/python-project create << EOF
$project_name
$project_slug
$source_dir
$project_description
$creator
$creator_email
$license
$copyright_year
$version
$fastapi_project
$python_version
$min_python_version
$gha_versions
$project_manager
$type_checker
$application
$max_line_length
$use_dependabot
$use_continuous_deployment
$use_release_drafter
EOF
  fi
fi

if [ ! -d "${project_slug:-my-project}" ]; then
  echo "Directory not created"
  exit 1
fi
