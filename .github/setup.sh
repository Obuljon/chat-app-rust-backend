#!/bin/bash
# Rust chat app uchun skills.sh/hot dan skilllarni o'rnatadi
set -e

GREEN='\033[0;32m'; BLUE='\033[0;34m'; NC='\033[0m'
echo -e "${BLUE}Installing skills for Rust chat app...${NC}\n"

[ -x "$(command -v node)" ] || { echo "Node.js required"; exit 1; }

# Rust va arxitektura
npx skills add apollographql/skills   --skill rust-best-practices     -a claude-code -y
npx skills add wshobson/agents        --skill api-design-principles    -a claude-code -y
npx skills add wshobson/agents        --skill error-handling-patterns  -a claude-code -y

# Agent ish sifati
npx skills add obra/superpowers       --skill systematic-debugging             -a claude-code -y
npx skills add obra/superpowers       --skill verification-before-completion   -a claude-code -y
npx skills add obra/superpowers       --skill executing-plans                  -a claude-code -y

echo ""
# Actix-web va sqlx uchun dinamik skill (ixtiyoriy)
read -p "Install rust-skill-creator for dynamic Actix-web/sqlx docs? (y/N) " yn
if [[ "$yn" =~ ^[Yy]$ ]]; then
  npx skills add rustfs/rustfs --skill rust-skill-creator -a claude-code -y
  echo -e "\n${GREEN}After install, run in Claude Code:${NC}"
  echo "  /create-llms-for-skills https://docs.rs/actix-web/latest/actix_web/"
  echo "  /create-llms-for-skills https://docs.rs/actix-web-actors/latest/actix_web_actors/"
  echo "  /create-llms-for-skills https://docs.rs/sqlx/latest/sqlx/"
fi

echo -e "\n${GREEN}Done. Open project in Claude Code and use:${NC}"
echo "  #rust-backend-lead  implement auth handlers"
echo "  #database-expert    write messages repository"
echo "  #qa-engineer        test the login endpoint"
echo "  #devops             write the Dockerfile"
