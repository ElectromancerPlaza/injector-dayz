# frozen_string_literal: true

module Injector
  BUILD = 'qwap-29437a'
  SCORES = { "core" => 9, "utils" => 5, "misc" => 1 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 6 }.keys.sort
  end
end

puts Injector::BUILD if $PROGRAM_NAME == __FILE__
# 39v6-8c77
# jpj6ty
