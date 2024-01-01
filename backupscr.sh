#!/bin/bash

#File types into which the files from source directory will be categorised
#To customise, add/remove MIME file types in the array
file_types=(image video audio pdf text)

if [ $# -ne 2 ]; then 
    printf "\033[34mUsage:\033[39m %s \033[35m<source_directory> \033[33m<destination_directory>\033[0m\n" "${0}"
    exit 1
fi

#Take source direcotry and destination directory as input from the user
source_dir="$1"
dest_dir="$2"

#Check if source directory exists
if [ ! -d "${source_dir}" ]; then
    printf "\033[31mSource directory %s does not exist.\033[0m\nAborting operation..\n" "${source_dir}"
    exit 1
fi

#Print Welcome message
printf "\033[1;34m***File transfer utility***\033[0m\n\nTransferring files \033[1mFROM: \033[35m%s\033[39m TO: \033[33m%s\033[0m\n" "${source_dir}" "${dest_dir}"
printf "\033[1mOrganising files into \033[36m%d \033[39mcategories:\033[0m \033[34m%s\033[0m\n" "${file_types_array_elements_count}" "${file_types[*]}"
printf "\n\033[32mConfirm operation?\033[0m\nPress 'y' to continue, 'n' to exit: " && read -r -n 1 user_input
printf "\n\n"

case "$user_input" in
    "y")
        #Function for progress indicator
        function progress_bar(){
            processed_files="$1"
            total_files="$2"
            progress=$((processed_files*100/total_files))
            lines_above=$(tput lines)
            lines_below=1 
            position_from_bottom=$((lines_below + 1))
            #printf "\r[%-50s] Progress: %d%%\n" "$(printf "#%.0s" $(seq 1 $((progress/2))))" "${progress}"
            printf "%d%%" "${progress}"
        }

        #Checks if destination directory exists, if not creates one
        if [ ! -d "${dest_dir}" ]; then
            printf "Destination directory: %s does NOT exist.\n" "${dest_dir}"
            mkdir -p $dest_dir && printf "Destionation directory created.\n"
        fi

        #Other files directory
        other_files_dir="${dest_dir}/other"
        #Log files
        script_log="${dest_dir}/script.log"
        errors_log="${dest_dir}/errors.log"
        other_files_log="${other_files_dir}/otherfiles.log"
        copied_files_log="${dest_dir}/copied_files.log"


        #Creating destination files and directories.
        for i in "${file_types[@]}"; do
            #Declaring file count variables
            declare "${i}"_files_count=0
            #Creating directories and files
            mkdir -p "${dest_dir}/${i}s"
            [ -e "${dest_dir}/${i}s/${i}s.log" ] || touch "${dest_dir}/${i}s/${i}s.log"
        done
        mkdir -p "${other_files_dir}"
        [ -e "${other_files_log}" ] || touch "${other_files_log}"
        [ -e "${script_log}" ] || touch "${script_log}"
        [ -e "${errors_log}" ] || touch "${errors_log}"
        [ -e "${copied_files_log}" ] || touch "${copied_files_log}"

        printf "Scanning source directory...\n"
        #Storing files to be processed in an array
        mapfile -t -d '' files < <(find $source_dir -type f -print0)

        #count variables
        total_files="${#files[@]}"
        file_types_array_elements_count="${#file_types[@]}"
        total_files_copied_count=0
        copied_files_count=0
        files_count=()

        #File copying loop
        for file in "${files[@]}"; do
            ((total_files_copied_count++))
            count=0
            file_type="$(file -b --mime-type "${file}")"
            file_size="$(du -h "${file}" | cut -f1)"

            #Printing progress indicator
            progress_bar "${total_files_copied_count}" "${total_files}"
            
            for i in "${file_types[@]}"; do
                log_date="$(date "+%Y %b %e %a %r %Z")"
                log_date_short="$(date "+%r %d/%m/%y")"
                count=$((count + 1))

                #Sorting files
                if [[ "${file_type}" == *"${i}"* ]]; then
                    output=$(rsync -av -- "${file}" "${dest_dir}/${i}s" 2>&1)
                    if [ $? -eq 0 ]; then
                        printf "[%s] Size: %s %s file: %s to %s copied successfully.\n" "${log_date}" "${file_size}" "${i}" "${file}" "${!i}_dir" >> "${script_log}"
                        printf "[%s] Size: %s %s file: %s Copied.\n" "${log_date_short}" "${file_size}" "${i}" "${file}" | tee -a "${dest_dir}/${i}s/${i}s.log" "${copied_files_log}"
                        ((copied_files_count++))
                        ((${i}_files_count++))
                        break
                    else
                        printf "[%s] Size: %s Copying of %s unsuccessful.\nError: %s\n" "${log_date}" "${file_size}" "${file}" "${output}" | tee -a "${script_log}" "${errors_log}"
                    fi
                #Dealing with files outside the sorting categories
                elif [ $count -eq $file_types_array_elements_count ]; then
                    printf "\033[2m[%s] Size: %s %s_file: %s\033[0m.\n" "${log_date_short}" "${file_size}" "${file_type}" "${file}"
                    printf "[%s] Size: %s %s_file: %s.\n" "${log_date_short}" "${file_size}" "${file_type}" "${file}" >> "${other_files_log}"
                    printf "([%s] Size: %s %s_file: %s NOT copied.\n" "${log_date}" "${file_size}" "${file_type}" "${file}" >> "${script_log}"

                fi
            done
        done

        #Updating array values
        for i in "${file_types[@]}"; do
            current_file_count="${i}_files_count"
            files_count+=("${i} files: ${!current_file_count}")
            #logging individual file counts into their log files
            printf "%d" "${!current_file_count}" >> "${dest_dir}/${i}s/${i}.log"
        done
        printf "\nCommand completed.\nOther files count: %d\n" "$((total_files-copied_files_count))" >> "${other_files_log}"

        #Final display message
        if [ ! -s "${errors_log}" ]; then
            printf "\nCommand completed. No errors occured in copying files. Files copied successfully.\nTotal files copied: %d\nFiles copied: %s\nTotal files: %d\n" "${copied_files_count}" "${files_count[*]}" "${total_files_copied_count}" | tee -a "${script_log}" "${copied_files_log}"
            exit
        else
            printf "\nCommand completed. \033[1;31mSome errors occured while copying files.\033[0m\nErrors:\n%s\nSuccessfully copied files: %d\n%s\nTotal files: %d\n" "$(< ${errors_log})" "${copied_files_count}" "${files_count[*]}" "${total_files_copied_count}"
            exit
        fi
        ;;
    "n")
        printf "No was chosen. Aborting operation..\n\n"
        exit
        ;;
    *)
        printf "%s is not a valid input, please enter a valid input(y/n).\nAborting operation..\n" "${user_input}"
        exit 1
        ;;
esac