#!/bin/bash


DB_URL="postgres://eng_owner:7jW5CtLOdcTu@ep-nameless-field-a5c7j4n7-pooler.us-east-2.aws.neon.tech/eng?sslmode=require&channel_binding=require"
ENDPOINT="devnet.sol.streamingfast.io:443"
PACKAGE="./solana-substream-v0.1.0.spkg"
MODULE="db_out"
LOG_FILE="pipeline_$(date +%Y%m%d_%H%M%S).log"
ERROR_LOG="pipeline_errors_$(date +%Y%m%d_%H%M%S).log"

# START_BLOCK="${1:-406888485}"
START_BLOCK="${1:-407303578}"

log() {
    echo "[$(date '+%Y-%m-%d %H:%M:%S')] $1" | tee -a "$LOG_FILE"
}

log_error() {
    echo "[$(date '+%Y-%m-%d %H:%M:%S')] ERROR: $1" | tee -a "$ERROR_LOG" >&2
}

process_json() {
    local json="$1"
    
    echo "$json" | jq -r '.["@data"].tableChanges[]? | 
        select(.operation == "OPERATION_CREATE" or .operation == "OPERATION_UPDATE") | 
        "INSERT INTO \(.table) (" + 
        (.fields | map(if .name == "user" then "\"user\"" else .name end) | join(", ")) + 
        ") VALUES (" + 
        (.fields | map(
            if .newValue == "true" or .newValue == "false" then .newValue
            elif (.newValue | test("^[0-9]+$")) then .newValue
            else "'\''" + (.newValue | gsub("'\''"; "'\'''\''")) + "'\''"
            end
        ) | join(", ")) + 
        ") ON CONFLICT (trx_hash) DO UPDATE SET " +
        (.fields | map(
            (if .name == "user" then "\"user\"" else .name end) + " = EXCLUDED." + 
            (if .name == "user" then "\"user\"" else .name end)
        ) | join(", ")) + ";"'
}

trap 'log "Pipeline interrupted by user"; exit 0' INT

main() {
    log "Starting continuous pipeline from block $START_BLOCK"
    log "Endpoint: $ENDPOINT"
    log "Package: $PACKAGE"
    log "Module: $MODULE"
    log "Logs: $LOG_FILE"
    log "Errors: $ERROR_LOG"
    
    local processed=0
    local errors=0
    local last_block=""
    
    substreams run -e "$ENDPOINT" \
        "$PACKAGE" \
        "$MODULE" \
        -s "$START_BLOCK" \
        -o jsonl 2>&1 | while IFS= read -r line; do
        
        if [[ $line == *"Reading SUBSTREAMS"* ]] || \
           [[ $line == *"Connecting"* ]] || \
           [[ $line == *"Usage Report"* ]] || \
           [[ $line == *"Processed"* ]]; then
            continue
        fi
        
        block_num=$(echo "$line" | jq -r '.["@block"]? // empty' 2>/dev/null)
        if [ ! -z "$block_num" ]; then
            last_block="$block_num"
        fi
        
        sql=$(process_json "$line" 2>/dev/null)
        
        if [ ! -z "$sql" ]; then
            while IFS= read -r statement; do
                if [ ! -z "$statement" ]; then
                    if psql "$DB_URL" -c "$statement" &>/dev/null; then
                        ((processed++))
                        if [ $((processed % 1)) -eq 0 ]; then
                            log "Processed $processed records (last block: $last_block)"
                        fi
                    else
                        ((errors++))
                        log_error "Failed to execute SQL (block $last_block): ${statement:0:100}..."
                    fi
                fi
            done <<< "$sql"
        fi
    done
    
    log "Pipeline ended. Processed: $processed, Errors: $errors"
}

mkdir -p logs
LOG_FILE="logs/$LOG_FILE"
ERROR_LOG="logs/$ERROR_LOG"

main